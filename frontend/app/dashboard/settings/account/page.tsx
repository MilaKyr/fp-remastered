'use client'

import { TextInput, Fieldset, PasswordInput, Group, Button, Stack, Space, Alert, Text, FocusTrap, PinInput, useComputedColorScheme, Divider } from "@mantine/core";
import React from "react";
import { isEmail, useForm } from "@mantine/form";
import { deleteAccount, enabledOtp, logout, logoutFrontend, purgeConsents, purgeProfiles, updateCredentials, updateUser, validateOtp } from "@/app/(auth)/utils";
import { encryptValue, getMasterKeyHash, reEncryptKeyWithEmail, validPassword } from "@/app/actions/crypto";
import { useForceUpdate } from "@mantine/hooks";
import { notifications } from "@mantine/notifications";
import { UserContext } from "@/app/contexts";
import { IconInfoTriangle } from "@tabler/icons-react";
import { nprogress } from "@mantine/nprogress";
import { useRouter } from "next/navigation";
import { modals } from "@mantine/modals";
import { UploadAvatar } from "@/app/components/DropZoneAvatar";
import { DataRequest } from "@/app/components/DataRequest";

export default function Account() {
    const router = useRouter();
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    const user = React.useContext(UserContext);
    const [avatar, setAvatar] = React.useState<string>(user?.photo || '');
    const [enabled2FA, setEnabled2FA] = React.useState(user?.otp_enabled);
    let code = React.useRef("");
    const forceUpdate = useForceUpdate();

    React.useEffect(() => {
        if (!user) {
            localStorage.clear();
            window.location.replace("/login");
            return;
        }
        async function check_otp() {
            const enabled = await enabledOtp();
            setEnabled2FA(enabled.on);
        }
        check_otp();
        form.initialize({
            name: user?.name || '',
            username: user?.username || '',
            photo: user?.photo || ''
        });
    }, [])



    const form = useForm({
        mode: "uncontrolled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            username: '',
            name: '',
            photo: '',
        }
    });

    const emailForm = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            email: '',
            password: '',
        },
        validate: {
            email: isEmail("Invalid email"),
        },
    });

    const changeEmail = async () => {
        try {
            let userKey = localStorage.getItem("userKey");
            const { email, password } = emailForm.getValues();
            const masterKeyHash = await getMasterKeyHash(password, email);
            const encryptedSymKey = await reEncryptKeyWithEmail(password, user!.email, email, userKey!);
            await updateCredentials(email, masterKeyHash, encryptedSymKey);
        } finally {
            logoutFrontend();
            nprogress.complete();
            router.push("/login?callbackUrl=/dashboard/settings/account");
        }
    }

    const updateEmail = async () => {
        nprogress.start();
        let userKey = localStorage.getItem("userKey");
        if (userKey === null) {
            localStorage.clear();
            logout();
            nprogress.complete();
            router.push("/login?callbackUrl=/dashboard/settings/account");
            return;
        }
        const { email, password } = emailForm.getValues();
        const isValidEmail = await validPassword(password, user!.email);
        if (!isValidEmail) {
            emailForm.setErrors({ "password": "Invalid password" });
            nprogress.complete();
            return;
        }
        if (user?.otp_enabled) {
            open2FaModal(changeEmail, 'Email has been changed')
        } else {
            await changeEmail();
        }

    }


    
    const updatePersonal = async (values: { username: string, name: string, photo: string }) => {
        let originalValues = JSON.stringify(values);
        let newValues = JSON.parse(originalValues);
        if (newValues.username.length > 0) {
            const decrypted = await encryptValue(newValues.username);
            if (decrypted) {
                newValues.username = decrypted;
            }
        }
        if (newValues.name.length > 0) {
            const decrypted = await encryptValue(newValues.name);
            if (decrypted) {
                newValues.name = decrypted;
            }
        }
        if (newValues.photo.length > 0) {
            const decrypted = await encryptValue(newValues.photo);
            if (decrypted) {
                newValues.photo = decrypted;
            }
        }
        try {
            await updateUser(newValues);
            notifications.show({
                color: 'green',
                title: 'Done!',
                message: 'You data has been updated',
            });
            forceUpdate()
            return;
        } catch (error) {
            notifications.show({
                color: 'red',
                title: 'Failed to update',
                message: 'Try in a few seconds...',
            })
        }
    }

    const openDeleteAccountModal = () =>
        modals.openConfirmModal({
            title: 'Delete your account',
            centered: true,
            children: (<>
                <Text size="sm">
                    Are you sure you want to delete your account? This action is destructive
                </Text>


            </>),
            labels: { confirm: 'Delete my account', cancel: "Cancel" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                if (user?.otp_enabled || enabled2FA) {
                    open2FaModal(async () => {
                        await deleteAccount();
                        logoutFrontend();
                        router.push("/");
                    }, 'Account has been deleted');

                } else {
                    try {
                        await deleteAccount();
                        notifications.show({
                            color: 'green',
                            title: 'Done!',
                            message: 'Account has been deleted',
                        });
                    } catch (err) {
                        notifications.show({
                            color: 'red',
                            title: 'Oops!',
                            message: 'Something went wrong! Try again in a few minutes...',
                        });
                    } finally {
                        logoutFrontend();
                        router.push("/");
                    }
                }
            },
        });


    const openDeleteProfilesModal = () =>
        modals.openConfirmModal({
            title: 'Purge all profiles',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete all of your profiles? This action is destructive.
                </Text>
            ),
            labels: { confirm: 'Purge all profiles', cancel: "Cancel" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                if (user?.otp_enabled || enabled2FA) {
                    open2FaModal(purgeProfiles, 'Profiles have been deleted')
                } else {
                    try {
                        await purgeProfiles();
                        notifications.show({
                            color: 'green',
                            title: 'Done!',
                            message: 'Profiles have been deleted',
                        });
                    } catch (err) {
                        notifications.show({
                            color: 'red',
                            title: 'Oops!',
                            message: 'Something went wrong! Try again in a few minutes...',
                        });
                    }
                }
            },
        });

    const open2FaModal = (onConfirm: () => Promise<void>, successMessage: string) =>
        modals.openConfirmModal({
            title: 'Confirm with Two-Factor Authentication',
            centered: true,
            children: (
                <Stack justify="center" align="center">
                    <Text>
                        Enter the 6-digit code generated by your authenticator app.
                    </Text>
                    <Stack gap={24} py={12}>
                        <FocusTrap active={true}>
                            <PinInput onChange={(value) => code.current = value} type={"number"} length={6} />
                        </FocusTrap>
                    </Stack>
                </Stack>
            ),
            labels: { confirm: 'Confirm', cancel: "Cancel" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                try {
                    let status = await validateOtp(code.current);
                    if (status === "success") {
                        await onConfirm();
                        notifications.show({
                            color: 'green',
                            title: 'Done!',
                            message: successMessage,
                        });
                    } else {
                        notifications.show({
                            color: 'red',
                            title: 'Oh no!',
                            message: 'The code verification failed. Try again',
                        });
                    }

                } catch (err) {
                    notifications.show({
                        color: 'red',
                        title: 'Oops!',
                        message: 'Something went wrong! Try again in a few minutes...',
                    });
                }

            },
        });

    const openDeleteConsentsModal = () =>
        modals.openConfirmModal({
            title: 'Purge all consents',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete all of your consents? Everywhere where you logged in through the Noone account, you'll need to login again
                </Text>
            ),
            labels: { confirm: 'Purge all consents', cancel: "Cancel" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                if (user?.otp_enabled || enabled2FA) {
                    open2FaModal(purgeConsents, 'Consents have been deleted')
                } else {
                    try {
                        await purgeConsents();
                        notifications.show({
                            color: 'green',
                            title: 'Done!',
                            message: 'Consents have been deleted',
                        });
                    } catch (err) {
                        notifications.show({
                            color: 'red',
                            title: 'Oops!',
                            message: 'Something went wrong! Try again in a few minutes...',
                        });
                    }
                }

            },
        });

    return (
        <>
            <form onSubmit={form.onSubmit(updatePersonal)} aria-label="Personal information form">
                <Fieldset legend="Customize account" aria-label="Personal information form">
                    <Stack>
                        <Group gap={64}>
                            <TextInput
                                w={"30%"}
                                maxLength={50}
                                label="Username"
                                key={form.key('username')}
                                {...form.getInputProps('username')}
                            />
                            <UploadAvatar initial={avatar} form={form} />

                        </Group>
                        <TextInput
                            w={"30%"}
                            maxLength={50}
                            label="Name"
                            key={form.key('name')}
                            {...form.getInputProps('name')}
                        />

                        <Space h="sm" />
                        <Group justify="flex-end">
                            <Button type="submit">Save</Button>
                        </Group>
                    </Stack>
                </Fieldset>
            </form>

            <Space h="md" />

            <form onSubmit={form.onSubmit(updateEmail)} aria-label="Email update form">
                <Fieldset legend="Change email">
                    <Alert
                        my={20}
                        radius="md" variant={"light"} color={computedColorScheme === "light" ? "#e8590c" : "yellow"} title="Warning" icon={<IconInfoTriangle aria-label="Important information icon"/>}>
                        Changing email will log you out.
                    </Alert>
                    <TextInput required label="New email" w={'50%'}
                        key={emailForm.key('email')}
                        {...emailForm.getInputProps('email')} />
                    <PasswordInput required label="Password" mt="md" w={'50%'}
                        key={emailForm.key('password')}
                        {...emailForm.getInputProps('password')} />

                    <Space h="sm" />
                    <Group justify="flex-end"><Button
                        type="submit">Save</Button></Group>

                </Fieldset>
            </form>

            <Space h="xl" />

            <DataRequest />

            <Space h="xl" />
            <Space h="xl" />

            <Fieldset mt={56} legend="Danger zone"
                styles={{
                    root: { borderColor: '#cf1e1e' },
                    legend: { color: computedColorScheme === "light" ? '#e03131' :  '#fa5252'},
                }}
            >
                <Group justify="space-between">
                    <Button onClick={() => openDeleteAccountModal()} variant="filled" autoContrast color={computedColorScheme === "light" ? "#e03131" : "red"}>Delete account</Button>
                    <Button onClick={() => openDeleteConsentsModal()} variant="outline" autoContrast color={computedColorScheme === "light" ? "#e03131" : "red"}>Purge consents</Button>
                    <Button onClick={() => openDeleteProfilesModal()} variant="outline" autoContrast color={computedColorScheme === "light" ? "#e03131" : "red"}>Purge profiles</Button>
                </Group>
            </Fieldset>



        </>
    )
}


