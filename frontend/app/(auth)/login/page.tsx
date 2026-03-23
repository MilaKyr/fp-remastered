'use client';
import React, { useCallback } from "react";
import {
  Button,
  Paper,
  PasswordInput,
  TextInput,
  Title,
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
import { cleanSearchParams } from "@/app/(auth)/login/utils";
import { nprogress } from "@mantine/nprogress";
import { LoginClientBanner } from "@/app/components/client/LoginClientBanner";

/**
 * Login page 
 */
export default function LoginForm() {
  // router to navigate user to the dashboard on successfull login
  const router = useRouter();
  // search params used if user is redirected for SSO
  const searchParams = useSearchParams();
  // destination 
  const callbackUrl = searchParams.get('callbackUrl') || '/dashboard';
  // login function
  const { login } = AuthActions();
  // RP if it is a SSO process
  const [client, setClient] = React.useState<ClientInfo>();
  // indicator, if resources are still loading and loading overlay must be present
  const [isLoading, setLoading] = React.useState<boolean>(true);
  // warning for too many submits
  const [orangeWarning, setOrangeWarning] = React.useState<boolean>(false);
  // warning that shows when user submit too many requests and is banned
  const [banWarning, setBanWarning] = React.useState<boolean>(false);
  // information warning for too many submited requests
  const [tooMuchReq, setTooMuchReq] = React.useState<boolean>(false);
  // indicator is login button should be in loading state
  const [loadingBtn, setLoadingBtn] = React.useState<boolean>(false);

  React.useEffect(() => {
    // initialise the page
    async function init() {
      // check if client ID is present in search params
      const clientId = searchParams.get("client_id");
      if (clientId) {
        // request RP's name and logo
        const client = await getClientBasic(clientId);
        setClient(client);
      }
      setLoading(false);
    }
    init();

  }, [])

  // clean search params before redirecting further
  const createQueryString = useCallback(() => cleanSearchParams(searchParams.toString()), [searchParams])

  // Login form, includes email and password
  const form = useForm({
    mode: "controlled",
    onSubmitPreventDefault: 'always',
    initialValues: {
      email: '', password: ''
    },
    validateInputOnChange: false,
    validate: {
      email: isEmail('Invalid email')
    },
  });

  // Submits the login attemp to the backed
  const handleSubmit = async (values: { email: string, password: string; }) => {
    // set loading button state
    setLoadingBtn(true);
    // start progress bar
    nprogress.start()
    // create master key hash
    const masterKeyHash = await getMasterKeyHash(values.password, values.email);
    // check if token is present. If token exists, user finishes registration
    let token: string | null | undefined;
    if (searchParams.has("token")) {
      token = searchParams.get("token");
    }
    // login user with email, master key hash and optionally token
    login(values.email, masterKeyHash, token)
      .json(async (user) => {
        // create stretched master key
        const stretched = await getStretchedhMasterKey(values.password, values.email);
        // save stretched master key in the local storage
        localStorage.setItem("stretchedMasterKey", Buffer.from(stretched).toString("hex"));
        // save user protected key in the local storage
        localStorage.setItem("userKey", user.key);
        // check if OTP is enabled, if true - redirect user to the 2FA page
        if (user.otp_enabled) {
          router.push("/login/two-factor-authentication?callbackUrl=" + callbackUrl + createQueryString())
        } else if (token !== undefined && token !== null) {
          // if token exists, add onboarding query paramater
          if (callbackUrl.startsWith("/dashboard")) {
            router.push(callbackUrl + "?" + createQueryString() + "?onboarding=true");
          }
          router.push(callbackUrl + "?" + createQueryString());
        } else {
          // redirect to the callback destination
          router.push(callbackUrl + "?" + createQueryString());
        }
        // complete the process
        nprogress.complete();
        setLoadingBtn(false);
      })
      .catch((err) => {
        // if error, show information about wrong login or password
        form.setErrors({ "password": "Login failed; Invalid email or password.", "email": "Login failed; Invalid email or password." })
        nprogress.complete();
        setLoadingBtn(false);
      });
  }

  // Throttling function
  // Checks how many time the function was called, and increases the wait time or blocks altogether
  const submitThrottler = useThrottledCallback(async (values:
    { email: string; password: string; }) => await handleSubmit(values), {
    // Dynamic wait time based on execution count
    wait: (throttler) => {
      return throttler.store.state.executionCount * 1_000 // Increase wait time with each execution
    },
    // Dynamic enabled state based on execution count
    enabled: (throttler) => {
      // show warning if execution time is between 10 and 15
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
        // show notification that the user is banned from login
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
      // Disable after 15 executions
      return throttler.store.state.executionCount < 15 
    }
  });

  // while resources are loading, show loading overlay
  if (isLoading) return <LoadingOverlay />

  return (
    <Stack align="center" my={120}>
      <Stack maw={520} miw={300}>
        {client ? <LoginClientBanner name={client.name} logo={client.logo} /> : <Title ta="center">Welcome back to NoOne!</Title>}
        <form onSubmit={form.onSubmit(submitThrottler)}>
          <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
            <TextInput
              id="email-field"
              withAsterisk
              label="Email"
              placeholder="you@noone.click"
              required
              key={form.key('email')}
              {...form.getInputProps('email')}
              radius="md" />
            <PasswordInput
              id="password-field"
              label="Password"
              placeholder="Your password"
              required
              mt="md"
              radius="md"
              key={form.key('password')}
              {...form.getInputProps('password')} />
            <Button
              id="submit"
              loading={loadingBtn}
              fullWidth
              mt="xl"
              radius="md"
              disabled={tooMuchReq}
              type={"submit"}>
              Log in
            </Button>
          </Paper>
        </form>
      </Stack>
    </Stack>
  )

}
