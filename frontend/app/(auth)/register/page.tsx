'use client';
import React from "react";
import { useDisclosure } from '@mantine/hooks';
import { FaCheckCircle } from "react-icons/fa";
import { CgDanger } from "react-icons/cg";
import { AuthHeader } from "@/app/components/header/AuthHeader";
import {
  Button,
  Container,
  Group,
  Paper,
  PasswordInput,
  Text,
  TextInput,
  Title,
  Stack,
  Image,
  Space,
} from '@mantine/core';
import * as crypto from 'node:crypto';
import { useForm, isEmail, hasLength, matchesField } from '@mantine/form';
import { notifications } from '@mantine/notifications';
import type { ZXCVBNResult } from 'zxcvbn';
import zxcvbn from "zxcvbn";
import { getMasterKeyHash, createEncryptedKey } from "@/app/actions/crypto";
import { useThrottledCallback } from '@tanstack/react-pacer'
import { PasswordStrength } from "@/app/components/password/PasswordStrength";
import { nprogress } from "@mantine/nprogress";
import { Footer } from "@/app/components/Footer";
import { Header } from "@/app/components/header/Header";
import Link from "next/link";


export default function RegistrationForm() {
  const [loading, { open, close }] = useDisclosure(false);
  const [tooMuchReq, handlerTooMuchReq] = useDisclosure(false);
  const [tooMuchPwnd, handlerTooMuchPwnd] = React.useState<boolean>(false);
  const [passwordChecked, setPasswordCheckedd] = React.useState(false);
  const [passwordBreachedStatus, setPasswordBreachedStatus] = React.useState('unchecked');
  const [passStrength, setPassStrength] = React.useState<ZXCVBNResult>();
  const [success, setSuccess] = React.useState<boolean>(false);
  const [orangeWarning, setOrangeWarning] = React.useState<boolean>(false);
  const [banWarning, setBanWarning] = React.useState<boolean>(false);
  const [loadingBtn, setLoadingBtn] = React.useState<boolean>(false);

  const estimatePassStrength = () => {
    let pass = form.getValues().password;
    if (pass.length > 0) {
      const res = zxcvbn(pass);
      setPassStrength(res);
    }
  }

  async function checkBreach(password: string): Promise<boolean> {
    const { prefix, suffix } = getPasswordHash(password);
    let data = await getPwned(prefix);
    let exists = existsInBreach(suffix, data);
    return exists;
  }

  function getPasswordHash(password: string): { prefix: string; suffix: string } {
    var shasum = crypto.createHash('sha1');
    shasum.update(password);
    let hashed = shasum.digest('hex');
    return { prefix: hashed.substring(0, 5), suffix: hashed.substring(5) }
  }

  function existsInBreach(suffix: string, data: string[]): boolean {
    let found = false;
    data.forEach((candidate: string) => {
      const info = candidate.split(":");
      if (info[0].toLowerCase() == suffix) {
        found = true;
      }
    });
    return found;
  }

  async function getPwned(hash: string): Promise<string[]> {
    let response = await fetch(`https://api.pwnedpasswords.com/range/${hash}`);
    let responseText = await response.text();
    return responseText.split("\n");
  }

  const submit = async (values: { email: string; password: string; confirmPassword: string; }) => {
    setLoadingBtn(true);
    const breached = await checkBreach(values.password);
    if (breached) {
      form.setErrors({ "password": "The password is breached! Create another one" });
      setLoadingBtn(false);
      return;
    }
    nprogress.start();
    const masterKeyHash = await getMasterKeyHash(values.password, values.email);
    const protectedSymmetricKey = await createEncryptedKey(values.password, values.email);
    const toSend = {
      email: values.email,
      master_password_hash: masterKeyHash,
      protected_symmetric_key: protectedSymmetricKey,
    };
    let response = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/api/register`,
      {
        headers: {
          "Content-Type": "application/json",
          "Access-Control-Allow-Origin": "*"
        },
        method: "POST",
        body: JSON.stringify(toSend)
      });
    if (response.status === 409) {
      form.setErrors({ email: 'Email already exists!' })
      setLoadingBtn(false);
      return;
    }
    setSuccess(true);
    nprogress.complete();
    setLoadingBtn(false);
  }

  const submitThrottler = useThrottledCallback(async (values:
    { email: string; password: string; confirmPassword: string; }) => await submit(values), {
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
        handlerTooMuchReq.open();
        if (!banWarning) {
          setBanWarning(true);
          notifications.show({
            title: 'Oh no!',
            message: 'You are baned from registering!',
            color: "red",
            autoClose: false
          });
        }
      }
      return throttler.store.state.executionCount < 15 // Disable after 50 executions
    }
  });

  const pwndThrottler = useThrottledCallback(async () => await checkPwned(), {
    // Dynamic wait time based on execution count
    wait: (throttler) => {
      return throttler.store.state.executionCount * 100 // Increase wait time with each execution
    },
    // Dynamic enabled state based on execution count
    enabled: (throttler) => {
      if (throttler.store.state.executionCount >= 50) {
        handlerTooMuchPwnd(true);
      }
      return throttler.store.state.executionCount < 50 // Disable after 50 executions
    }
  });

  const form = useForm({
    mode: 'controlled',
    onSubmitPreventDefault: 'always',
    initialValues: { email: '', password: '', confirmPassword: '' },
    validateInputOnChange: true,
    validate: {
      email: isEmail('Invalid email'),
      password: hasLength(
        { min: 16, max: 4096 },
        'Password must be al least 16 characters long'
      ),
      confirmPassword: matchesField(
        'password',
        'Passwords are not the same'
      ),
    },
  });

  const checkPwned = async () => {
    const possibPassword = form.getValues().password;
    if (possibPassword.length > 0) {
      open();
      const isBrached = await checkBreach(possibPassword);
      setPasswordBreachedStatus(isBrached ? "breached" : "unbreached");
      setPasswordCheckedd(true);
      close();
    }
  }


  return (
    <>
      <Header >
        <Group align="center" justify="space-between">
        <Link href="/" >
          <Image
            w="auto"
            fit="contain"
            src='/logoHorisontal-1.png' />
        </Link>
        <Button variant="filled" size="md" component={Link} href={"/login"}>Log in</Button>
        </Group>
      </Header>
      {!success ? (
        <Container size={420} my={40}>
          <Title ta="center" >
            Welcome to NoOne!
          </Title>
          <form onSubmit={form.onSubmit(submitThrottler)}>
            <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
              <TextInput
                label="Email"
                placeholder="you@noone.click"
                required
                radius="md"
                key={form.key('email')}
                {...form.getInputProps('email')} />
              <PasswordInput
                description="This should be a strong password, minimum 16 characters long"
                label="Password"
                placeholder="Your password"
                required mt="md"
                radius="md"
                onMouseLeave={() => estimatePassStrength()}
                key={form.key('password')}
                {...form.getInputProps('password')} />
              <PasswordStrength passwordStrength={passStrength} />
              <PasswordInput
                label="Repeat the password"
                placeholder="Your password"
                required mt="md"
                radius="md"
                key={form.key('confirmPassword')}
                {...form.getInputProps('confirmPassword')} />

              <Group justify="space-between" mt="lg">

                <Button variant="light"
                  disabled={(form.getValues().password.length == 0) || tooMuchPwnd}
                  loading={loading}
                  onClick={pwndThrottler}
                >
                  Check my password in known databreaches
                </Button>
                {passwordChecked ? (
                  <Group gap={5}>
                    {passwordBreachedStatus === "unbreached" ? <FaCheckCircle color={"green"} /> : <CgDanger color="red" />}
                    <Text
                      size="sm"
                      c={passwordBreachedStatus === "unbreached" ? "green" : "red"}>
                      {passwordBreachedStatus === "unbreached" ? "No breaches" : "Breached! Consider changing the password"}
                    </Text>
                  </Group>
                )
                  : null}

              </Group>
              <Button
                loading={loadingBtn}
                fullWidth
                disabled={tooMuchReq}
                mt="xl"
                type={'submit'} radius="md">
                Sign up
              </Button>
            </Paper>
          </form>
        </Container>
      ) : (

        <Stack align="center" justify="center" px={64} py={120}>
          <Stack align="flex-start" justify="flex-start">

          
          <Group gap={80} align="center" justify="flex-start">
            <Image
              w="auto"
              src={"/email_opened.png"}
            />
            <Stack gap={32}>
              <Stack gap={24}>

              
              <Title>Activate Your Account</Title>
              <Text>We’ve sent an activation link to {form.values.email} — please check your inbox (and spam folder, just in case!).</Text>
              <Text>Click the link in the email to activate your NoOne account.</Text>
              <Text><Text fw={700} component="span">Didn’t get the email?</Text> You might already have a NoOne account with this email.</Text>
              <Text>Try <Text component="a" href={"/login"}>logging</Text> in to update your profile — or give it another go in a few minutes. Sometimes it’s just a small technical hiccup!</Text>
            </Stack>
            </Stack>
          </Group>
          </Stack>
        </Stack>
      )}
      <Footer fixed />
    </>
  )
}