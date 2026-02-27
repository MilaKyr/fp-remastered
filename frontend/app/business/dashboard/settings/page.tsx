'use client'

import { PhotoFieldSecondary } from "@/app/components/forms/fields/Personal";
import { ClientContext } from "@/app/contexts";
import { Stack, Button, TextInput, Fieldset,
    Group, Space, Text, Alert,
    useComputedColorScheme
 } from "@mantine/core";
import { isEmail, useForm } from "@mantine/form";
import { modals } from "@mantine/modals";
import { notifications } from "@mantine/notifications";
import { IconInfoTriangle } from "@tabler/icons-react";
import React from "react";

export default function BusinessSettings() {
    const me = React.useContext(ClientContext);
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    React.useEffect(() => {
        if (me) {
            emailForm.initialize({
                old_email: me?.email,
                new_email: ''
            });
        }
        
    }, [me])
    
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
                    onConfirm: async () => {   },
                });
    return (
        <Stack>
            <form >
                <Fieldset legend="Change email">
                    <Alert
                        my={20}
                        radius="md" variant={ "light" } color={computedColorScheme  === "light" ? "#e8590c" : "yellow"} title="Warning" icon={<IconInfoTriangle />}>
                        Changing email will log you out.
                    </Alert>
                    <TextInput required label="Current email" w={'50%'}
                        key={emailForm.key('old_email')}
                        {...emailForm.getInputProps('old_email')} />
                    
                    <TextInput required label="New email" w={'50%'}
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
                    legend: { color: '#e03131' },
                }}
            >
                <Group justify="space-between">
                    <Button onClick={() => openDeleteAccountModal()} variant="filled" autoContrast  color={computedColorScheme === "light" ? "#e03131" : "red"}>Delete account</Button>
                </Group>
            </Fieldset>
        </Stack>
    )
}