'use client';
import React from "react";
import { useDisclosure } from '@mantine/hooks';
import { FaCheckCircle } from "react-icons/fa";
import { CgDanger } from "react-icons/cg";
import {
  Button,
  Group,
  Paper,
  PasswordInput,
  Text,
  TextInput,
  Title,
  Stack,
  useComputedColorScheme,
  Highlight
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
import { RegistrationEmail } from "@/app/components/RegistrationEmail";
import { modals } from "@mantine/modals";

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
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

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

  const check = async (values: { email: string; password: string; confirmPassword: string; }) => {
    const breached = await checkBreach(values.password);
    if (breached) {
      form.setErrors({ "password": "The password is breached! Create another one" });
      setLoadingBtn(false);
      return;
    }
    await onConfirm(values);
  }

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
      onConfirm: () => { submitThrottler(values)}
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
                  label="Email"
                  placeholder="you@noone.click"
                  required
                  radius="md"
                  key={form.key('email')}
                  {...form.getInputProps('email')} />
                <PasswordInput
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
                        {passwordBreachedStatus === "unbreached" ? "✨ No breaches!" : "Breached! Please, create another password"}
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
          </Stack>
        </Stack>
      ) : <RegistrationEmail email={form.values.email} />}

    </Stack>
  )
}