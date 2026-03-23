'use client'

import { logout } from "@/app/(auth)/utils";
import {
    Stack, Button, TextInput, Fieldset,
    Group, Space, Text, Alert,
    useComputedColorScheme
} from "@mantine/core";
import { isEmail, useForm } from "@mantine/form";
import { modals } from "@mantine/modals";
import { notifications } from "@mantine/notifications";
import { IconInfoTriangle } from "@tabler/icons-react";
import React from "react";
import { getContactEmail, updateEmail } from "../../requests";
import { useRouter } from "next/navigation";
import { useViewportSize } from "@mantine/hooks";

/**
 * RP settings page
 */
export default function BusinessSettings() {
    // router for redirection 
    const router = useRouter();
    // color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // screen width
    const { width } = useViewportSize();

    React.useEffect(() => {
        // initiate the page by fetching the contact email
        async function init() {
            const email = await getContactEmail();
            emailForm.initialize({
                old_email: email,
                new_email: ''
            });

        }
        init();
    }, [])

    // Update contact email
    const update = async (values: { old_email: string, new_email: string }) => {
        const status = await updateEmail(values.new_email);
        // if update was successful, logout the RP and redirect to login page
        if (status === "success") {
            logout();
            router.push("/business/login");
        } else {
            notifications.show({
                color: "red",
                title: "Fill out at least one redirect URL",
                message: 'If you plan to use authorisation with us, you should provide the URL to redirect users to.',
                withCloseButton: true,
                autoClose: false
            })
        }
    }

    // email form
    const emailForm = useForm({
        mode: "uncontrolled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            old_email: '',
            new_email: '',
        },
        validate: {
            old_email: isEmail("Invalid email"),
            new_email: isEmail("Invalid email"),
        },
    });

    // Modal that conforms the RP actions to delete an account
    const openDeleteAccountModal = () =>
        modals.openConfirmModal({
            title: 'Delete your account',
            centered: true,
            children: (<>
                <Text size="sm">
                    Are you sure you want to delete your account? This action is destructive
                </Text>


            </>),
            labels: { confirm: 'Delete my account', cancel: "No don't delete it" },
            confirmProps: { color: 'red' },
            onConfirm: async () => { },
        });

    return (
        <Stack justify="center" align="center">
            <Stack maw={1560} miw={width * 0.5}>
                <form onSubmit={emailForm.onSubmit(update)}>
                    <Fieldset legend="Change email">
                        <Alert
                            id='alert'
                            my={20}
                            radius="md" variant={"light"} color={computedColorScheme === "light" ? "#e8590c" : "yellow"} title="Warning" icon={<IconInfoTriangle aria-label="Important information" />}>
                            Changing email will log you out.
                        </Alert>
                        <TextInput 
                        id='current-email'
                        required label="Current email" w={'50%'}
                            key={emailForm.key('old_email')}
                            {...emailForm.getInputProps('old_email')} />

                        <TextInput 
                         id='new-email'
                         required label="New email" w={'50%'}
                            key={emailForm.key('new_email')}
                            {...emailForm.getInputProps('new_email')} />

                        <Space h="sm" />
                        <Group justify="flex-end"><Button
                            type="submit">Save</Button></Group>

                    </Fieldset>
                </form>

                <Space h="xl" />

                <Fieldset legend="Danger zone"
                    styles={{
                        root: { borderColor: '#cf1e1e' },
                        legend: { color: computedColorScheme === "light" ? '#e03131' : '#fa5252' },
                    }}
                >
                    <Group justify="space-between">
                        <Button onClick={() => openDeleteAccountModal()} variant="filled" autoContrast color={computedColorScheme === "light" ? "#e03131" : "red"}>Delete account</Button>
                    </Group>
                </Fieldset>
            </Stack>

        </Stack>
    )
}