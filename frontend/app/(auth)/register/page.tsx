'use client';
import React from "react";
import { useDisclosure } from '@mantine/hooks';
import {
  Button,
  Paper,
  PasswordInput,
  Text,
  TextInput,
  Title,
  Stack,
  useComputedColorScheme,
  Highlight
} from '@mantine/core';
import { useForm, isEmail, hasLength, matchesField } from '@mantine/form';
import { notifications } from '@mantine/notifications';
import type { ZXCVBNResult } from 'zxcvbn';
import zxcvbn from "zxcvbn";
import { getMasterKeyHash, createEncryptedKey } from "@/app/actions/crypto";
import { useThrottledCallback } from '@tanstack/react-pacer'
import { PasswordStrength } from "@/app/components/password/PasswordStrength";
import { nprogress } from "@mantine/nprogress";
import { RegistrationEmail } from "@/app/components/RegistrationEmail";
import { modals } from "@mantine/modals";
import { registerUser } from "../utils";
import { ConflictError } from "@/app/components/errorTypes";
import { checkBreach } from "./utils";
import { PasswordPwnd } from "@/app/components/password/PasswordPwnd";


/**
 * Registration page
 * 
 * Renders the registration form, and after successful registration instructs 
 * user to check their email and finish the registration process
 * 
 * Includes throttoling when submitting form and checking password for breaches
 */
export default function RegistrationForm() {
  // indicator if too much requests were submitted
  const [tooMuchReq, handlerTooMuchReq] = useDisclosure(false);
  // paasword strength
  const [passStrength, setPassStrength] = React.useState<ZXCVBNResult>();
  // indicator is the registration was successful
  const [success, setSuccess] = React.useState<boolean>(false);
  // warning for too many submits
  const [orangeWarning, setOrangeWarning] = React.useState<boolean>(false);
  // warning that shows when user submit too many requests and is banned
  const [banWarning, setBanWarning] = React.useState<boolean>(false);
  // indicator is login button should be in loading state
  const [loadingBtn, setLoadingBtn] = React.useState<boolean>(false);
  // gets user's color scheme 
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  // Estimates the password strength with zxcvbn library
  const estimatePassStrength = () => {
    let pass = form.getValues().password;
    // check only if password is not empty
    if (pass.length > 0) {
      const res = zxcvbn(pass);
      setPassStrength(res);
    }
  }

  // submit the registration form
  const submit = async (values: { email: string; password: string; confirmPassword: string; }) => {
    // set loading state for registration button
    setLoadingBtn(true);
    // check the password for breaches
    const breached = await checkBreach(values.password);
    // if password is breached, show error to the user
    if (breached) {
      form.setErrors({ "password": "The password is breached! Create another one" });
      setLoadingBtn(false);
      return;
    }
    // start progress bar
    nprogress.start();
    // create master key hash form user's email and password
    const masterKeyHash = await getMasterKeyHash(values.password, values.email);
    // create encrypted symmetric key
    const protectedSymmetricKey = await createEncryptedKey(values.password, values.email);
    try {
      // try registering user
      await registerUser(values.email, masterKeyHash, protectedSymmetricKey);
    } catch (error) {
      // if Conflict error is retuned, inform the user about the email being already registered
      if (error instanceof ConflictError) {
        form.setErrors({ email: 'Email already exists!' })
        setLoadingBtn(false);
        return;
      } else {
        notifications.show({
          title: "Oops! Something went wrong!",
          message: "Try again in a few minutes",
          color: "red"
        })
      }
    } finally {
      // finally, set the success to true
      setSuccess(true);
      nprogress.complete();
      setLoadingBtn(false);
    }
  }

  // Throttling function
  // Checks how many time the function was called, and increases the wait time or blocks altogether
  const submitThrottler = useThrottledCallback(async (values:
    { email: string; password: string; confirmPassword: string; }) => await submit(values), {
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
      return throttler.store.state.executionCount < 15 // Disable after 15 executions
    }
  });


  // Registration form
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

  // Check if password was breached
  const check = async (values: { email: string; password: string; confirmPassword: string; }) => {
    const breached = await checkBreach(values.password);
    if (breached) {
      form.setErrors({ "password": "The password is breached! Create another one" });
      setLoadingBtn(false);
      return;
    }
    await onConfirm(values);
  }

  // Confirm modal about data encryption
  const onConfirm = async (values: { email: string; password: string; confirmPassword: string; }) =>
    modals.openConfirmModal({
      title: 'Important!',
      centered: true,
      children: (
        <>
          <Text >
            Please make sure you store the password securely, either in a password manager or elsewhere.
            This password is used to <Text component="span" fw={700}>encrypt and decrypt</Text> your data,
          </Text>
          <Highlight size="md" color="red" highlight=" if you lose it, you won't be able to recover your data">so if you lose it, you won't be able to recover your data. </Highlight>
        </>

      ),
      labels: { confirm: 'I understand, sign me up!', cancel: "Cancel" },
      onConfirm: () => { submitThrottler(values) }
    });

  return (
    <Stack justify="center" align="center">
      {!success ? (
        <Stack maw={520}>
          <Stack px={{ xs: 0, sm: 0, md: 64, lg: 64, xl: 64 }}
            py={{ base: 60, xs: 120, sm: 120, md: 120, lg: 120, xl: 120 }}>
            <Title ta="center" >
              Welcome to NoOne!
            </Title>
            <form onSubmit={form.onSubmit(check)}>
              <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
                <TextInput
                  id="email-field"
                  label="Email"
                  placeholder="you@noone.click"
                  required
                  radius="md"
                  key={form.key('email')}
                  {...form.getInputProps('email')} />
                <PasswordInput
                  id="password-field"
                  description={<Text component="span" size="xs" c={computedColorScheme === "dark" ? "#868e96" : "#495057"}>This should be a strong password, minimum 16 characters long</Text>}
                  label="Password"
                  placeholder="Your password"
                  required mt="md"
                  radius="md"
                  onMouseLeave={() => estimatePassStrength()}
                  key={form.key('password')}
                  {...form.getInputProps('password')} />
                <PasswordStrength passwordStrength={passStrength} />
                <PasswordInput
                  id="repeat-password-field"
                  label="Repeat the password"
                  placeholder="Your password"
                  required mt="md"
                  radius="md"
                  key={form.key('confirmPassword')}
                  {...form.getInputProps('confirmPassword')} />

                <PasswordPwnd password={form.getValues().password} />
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
          </Stack>
        </Stack>
      ) : <RegistrationEmail email={form.values.email} />}

    </Stack>
  )
}