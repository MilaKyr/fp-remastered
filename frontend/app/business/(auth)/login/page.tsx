'use client';
import React from "react";
import {
    Button,
    Paper,
    TextInput,
    Title,
    Stack,
    Group,
    Text,
    UnstyledButton,
} from '@mantine/core';
import { useForm, isEmail } from '@mantine/form';
import { useRouter, useSearchParams } from "next/navigation";
import { IconArrowLeft } from "@tabler/icons-react";
import { useDisclosure } from "@mantine/hooks";
import { useThrottledCallback } from '@tanstack/react-pacer';
import { loginClient, sendClientEmail } from "@/app/(auth)/utils";
import { nprogress } from "@mantine/nprogress";
import { completeRegistration } from "../../requests";
import { LoginPinInput } from "@/app/components/forms/fields/PinInputs";

/**
 * RP login page
 */
export default function LoginForm() {
    // query parameters from URL
    const searchParams = useSearchParams();
    // router to redirect RP
    const router = useRouter();
    // indicator if resources has been loaded
    const [loadingBtn, setLoadingBtn] = React.useState<boolean>(false);
    // inidcator if code was sent on email
    const [codeSent, { toggle }] = useDisclosure();

    // login form
    const emailForm = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            email: '',
        },
        validateInputOnChange: false,
        validate: {
            email: isEmail('Invalid email')
        },
    });

    // Code form
    const codeForm = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            code: '',
        },
        validateInputOnChange: false,
    });

    /**
     * Submits client email to the backend
     */
    const submitClientEmail = async (values: { email: string }) => {
        setLoadingBtn(true);
        nprogress.start();
        try {
            // if token is present, RP finishes up the registration and doesn't need the code to be sent.
            // redirects directly to the dashboard
            const token = searchParams.get("token")
            if (token) {
                const status = await completeRegistration(emailForm.values.email, token);
                if (status === "success") {
                    nprogress.complete();
                    setLoadingBtn(false);
                    router.push("/business/dashboard");
                    return;
                }
            }
            // send email
            let status = await sendClientEmail(values.email);
            if (status === "success") {
                toggle();
            }
        } catch (err) {
            emailForm.setErrors({ email: "Invalid email" });
        } finally {
            nprogress.complete();
            setLoadingBtn(false);
        }
    }

    // Prevents multiple form submittions
    const resendThrottler = useThrottledCallback(async (values:
        { email: string; }) => await resend(values), {
        // Dynamic wait time based on execution count
        wait: (throttler) => {
            return throttler.store.state.executionCount * 1_000 // Increase wait time with each execution
        },
        // Dynamic enabled state based on execution count
        enabled: (throttler) => {
            return throttler.store.state.executionCount < 10 // Disable after 10 executions
        }
    });

    // Resends the code to the email
    const resend = async (values: { email: string }) => {
        setLoadingBtn(true);
        nprogress.start();
        try {
            let status = await sendClientEmail(values.email);
        } catch (err) {
            emailForm.setErrors({ email: "Invalid email" });
        } finally {
            nprogress.complete();
            setLoadingBtn(false);
        }
    }

    // Submit the code to the backend
    const submitCode = async (values: { code: string }) => {
        setLoadingBtn(true);
        nprogress.start()
        try {
            const status = await loginClient(emailForm.values.email, values.code);
            if (status === "success") {
                router.push("/business/dashboard");
            } else {
                throw Error();
            }
        } catch (err) {
            codeForm.setErrors({ "code": "Login failed; Invalid email or code." });
        } finally {
            nprogress.complete();
            setLoadingBtn(false);
        }
    }

    return (
        <Stack align="center" my={120}>
            <Stack maw={520}>
                <Title ta="center">Welcome back to NoOne!</Title>
                {codeSent ? (

                    <form onSubmit={codeForm.onSubmit(submitCode)}>
                        <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
                            <Stack py={20} gap={5} justify="center" align="center">
                                <Title order={5}>Enter the code from the email</Title>
                                <Group gap={5}>
                                    <Text size="sm">The code will be active for 5 minutes.</Text>
                                    <UnstyledButton
                                        onClick={() => resendThrottler(emailForm.getValues())}>
                                        <Text size="sm" c="blue" td={"underline"}>Resend</Text></UnstyledButton></Group>
                            </Stack>
                            <LoginPinInput
                                id="login-input"
                                length={8}
                                {...codeForm.getInputProps('code')} />

                            <Group justify="space-around">
                                <Button
                                    onClick={toggle}
                                    leftSection={<IconArrowLeft size={16} aria-label="Go back icon" />}
                                    mt="xl"
                                    radius="md"
                                    variant="subtle"
                                >
                                    Back
                                </Button>

                                <Button

                                    loading={loadingBtn}
                                    mt="xl"
                                    radius="md"
                                    type={"submit"}>
                                    Log in
                                </Button>

                            </Group>

                        </Paper>
                    </form>
                ) : (
                    <form onSubmit={emailForm.onSubmit(submitClientEmail)}>
                        <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
                            <TextInput
                                 id="email-input"
                                withAsterisk
                                label="Your company email"
                                placeholder="you@awesome.company"
                                required
                                key={emailForm.key('email')}
                                {...emailForm.getInputProps('email')}
                                radius="md" />
                            <Button
                                loading={loadingBtn}
                                fullWidth
                                mt="xl"
                                radius="md"
                                type={"submit"}>
                                Continue
                            </Button>
                        </Paper>
                    </form>
                )}
            </Stack>
        </Stack>
    )

}
