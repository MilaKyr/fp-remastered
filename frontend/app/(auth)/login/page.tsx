'use client';
import React, { useCallback } from "react";
import { AuthHeader } from "@/app/components/header/AuthHeader";
import {
  Button,
  Checkbox,
  Container,
  Group,
  Paper,
  PasswordInput,
  Text,
  TextInput,
  Title,
  Avatar,
  Stack,
} from '@mantine/core';
import { useForm, isEmail } from '@mantine/form';
import { notifications } from '@mantine/notifications';
import { getMasterKeyHash, getStretchedhMasterKey } from "@/app/actions/crypto";
import { useThrottledCallback } from '@tanstack/react-pacer'
import { useRouter, useSearchParams } from "next/navigation";
import { AuthActions, getClientBasic } from "@/app/(auth)/utils";
import { ClientInfo } from "@/app/components/dashboard/types";
import LoadingOverlay from "@/app/components/LoadingOverlay";


export default function LoginForm() {
  const router = useRouter();
  const searchParams = useSearchParams();
  const callbackUrl = searchParams.get('callbackUrl') || '/dashboard';
  const { login } = AuthActions();
  const [client, setClient] = React.useState<ClientInfo>();
  const [isLoading, setLoading] = React.useState<boolean>(true);
  const [orangeWarning, setOrangeWarning] = React.useState<boolean>(false);
  const [banWarning, setBanWarning] = React.useState<boolean>(false);
  const [tooMuchReq, setTooMuchReq] = React.useState<boolean>(false);

  React.useEffect(() => {
    async function init() {
      const clientId = searchParams.get("client_id");
      if (clientId) {
        const client = await getClientBasic(clientId);
        setClient(client);
      }
    }
    init();
    setLoading(false);

  }, [])

  const createQueryString = useCallback(() => {
    const params = new URLSearchParams(searchParams.toString())
    params.delete("callbackUrl")
    params.delete("login_required")
    return params.toString()
  },
    [searchParams]
  )

  const form = useForm({
    mode: "controlled",
    onSubmitPreventDefault: 'always',
    initialValues: {
      email: '', password: '', remember: false
    },
    validateInputOnChange: false,
    validate: {
      email: isEmail('Invalid email')
    },
  });

  const handleSubmit = async (values: { email: string, password: string; remember: boolean }) => {
    const masterKeyHash = await getMasterKeyHash(values.password, values.email);
    login(values.email, masterKeyHash)
      .json(async (user) => {
        const stretched = await getStretchedhMasterKey(values.password, values.email);
        localStorage.setItem("stretchedMasterKey", Buffer.from(stretched).toString("hex"));
        localStorage.setItem("userKey", user.key);
        if (user.otp_enabled) {
          router.push("/login/two-factor-authentication?callbackUrl=" + callbackUrl + createQueryString())
        } else {
          router.push(callbackUrl + "?" + createQueryString());
        }
      })
      .catch((err) => {
        form.setErrors({ "password": "Login failed; Invalid email or password.", "email": "Login failed; Invalid email or password." })
      });
  }


  const submitThrottler = useThrottledCallback(async (values:
    { email: string; password: string; remember: boolean; }) => await handleSubmit(values), {
    // Dynamic wait time based on execution count
    wait: (throttler) => {
      return throttler.store.state.executionCount * 1_000 // Increase wait time with each execution
    },
    // Dynamic enabled state based on execution count
    enabled: (throttler) => {
      if (throttler.store.state.executionCount >= 10 && throttler.store.state.executionCount < 15) {
        if (!orangeWarning) {
          setOrangeWarning(true);
          notifications.show({
            title: 'Warning!',
            message: 'Too many requests will result in a ban!',
            color: "orange",
            autoClose: false
          });
        }

      } else if (throttler.store.state.executionCount >= 15) {
        setTooMuchReq(true);
        if (!banWarning) {
          setBanWarning(true);
          notifications.show({
            title: 'Oh no!',
            message: 'You are baned from logging in!',
            color: "red",
            autoClose: false
          });
        }
      }

      return throttler.store.state.executionCount < 15 // Disable after 50 executions
    }
  });

  if (isLoading) return <LoadingOverlay />

  return (
    <>
      {!client && <AuthHeader button={{ name: "Sign up", link: "/register" }} />}
      <Container size={420} my={40}>
        {client ? (
          <Stack justify="center" align="center" gap={4}>
            <Avatar style={{ marginBottom: 25 }} size="xl" src={`data:image/png;base64,${client.logo}`} />
            <Group gap={5}><Text size="md">Sign in to</Text><Text size="md" fw={700}>No1</Text></Group>
            <Group gap={5}><Text size="lg">to continue to</Text><Text size="lg" fw={700}>{client.name}</Text></Group>
          </Stack>) : (
          <Title ta="center">Welcome back to No1!</Title>
        )}



        <form onSubmit={form.onSubmit(submitThrottler)}>
          <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
            <>
              <TextInput
                withAsterisk
                label="Email"
                placeholder="you@mantine.dev"
                required
                key={form.key('email')}
                {...form.getInputProps('email')}
                radius="md" />
              <PasswordInput
                label="Password"
                placeholder="Your password"
                required
                mt="md"
                radius="md"
                key={form.key('password')}
                {...form.getInputProps('password')} />
              <Group justify="space-between" mt="lg">
                <Checkbox
                  label="Remember this device"
                  key={form.key('remember')}
                  {...form.getInputProps('remember')}
                />
              </Group>
              <Button
                fullWidth
                mt="xl"
                radius="md"
                disabled={tooMuchReq}
                type={"submit"}>
                Log in
              </Button></>



          </Paper>
        </form>
      </Container>
    </>
  )

}
