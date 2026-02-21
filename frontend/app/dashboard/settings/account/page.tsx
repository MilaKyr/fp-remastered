'use client'

import Resizer from "react-image-file-resizer";
import { PhotoFieldSecondary } from "@/app/components/forms/fields/Personal";
import { getUserName } from "@/app/components/utils";
import { TextInput, Fieldset, PasswordInput, Avatar, Group, Button, Stack, Space, Alert, Text } from "@mantine/core";
import React from "react";
import { isEmail, useForm } from "@mantine/form";
import { deleteAccount, logout, logoutFrontend, purgeConsents, purgeProfiles, updateCredentials, updateUser } from "@/app/(auth)/utils";
import { encryptValue, getMasterKeyHash, reEncryptKeyWithEmail, validPassword } from "@/app/actions/crypto";
import { useForceUpdate } from "@mantine/hooks";
import { notifications } from "@mantine/notifications";
import { UserContext } from "@/app/contexts";
import { IconInfoTriangle } from "@tabler/icons-react";
import { nprogress } from "@mantine/nprogress";
import { useRouter } from "next/navigation";
import { modals } from "@mantine/modals";
import { base64Image } from "@/app/components/utils";

export default function Account() {
    const router = useRouter();
    const user = React.useContext(UserContext);
    const [avatar, setAvatar] = React.useState<string>(user?.photo || '');
    const forceUpdate = useForceUpdate();

    React.useEffect(() => {
        if (!user) {
            localStorage.clear();
            window.location.replace("/login");
            return;
        }
        form.initialize({
            name: user?.name || '',
            username: user?.username || '',
            photo: user?.photo || ''
        });
        emailForm.initialize({
            email: user?.email || '',
            password: ''
        })
    }, [])



    const acceptFile = async (file: File | null) => {
        if (file) {
            try {
                Resizer.imageFileResizer(file, 520, 520, "JPEG", 100, 0,
                    async (uri: string | File | Blob | ProgressEvent<FileReader>) => {
                        if (uri instanceof File) {
                            let buffer = await uri.arrayBuffer();
                            const imgBase64 = Buffer.from(buffer).toString("base64");
                            setAvatar(imgBase64);
                            form.setValues({ "photo": imgBase64 });
                        }
                        return;
                    },
                    "file", 54, 54);
            } catch (err) {
                return;
            }
        }
    }

    const form = useForm({
        mode: "controlled",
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
        try {
            const masterKeyHash = await getMasterKeyHash(password, email);
            const encryptedSymKey = await reEncryptKeyWithEmail(password, user!.email, email, userKey);
            await updateCredentials(email, masterKeyHash, encryptedSymKey);
        } finally {
            logoutFrontend();
            nprogress.complete();
            router.push("/login?callbackUrl=/dashboard/settings/account");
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
            const decrypted = await encryptValue(newValues);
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
            children: (
                <Text size="sm">
                    Are you sure you want to delete your account? This action is destructive
                </Text>
            ),
            labels: { confirm: 'Delete my account', cancel: "No don't delete it" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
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
            },
        });


    const openDeleteProfilesModal = () =>
        modals.openConfirmModal({
            title: 'Delete all profiles',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete all of your profiles? This action is destructive.
                </Text>
            ),
            labels: { confirm: 'Delete all profiles', cancel: "No don't delete them" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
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



            },
        });

    const openDeleteConsentsModal = () =>
        modals.openConfirmModal({
            title: 'Delete all consents',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete all of your consents? Everywhere where you logged in through the Noone account, you'll need to login again
                </Text>
            ),
            labels: { confirm: 'Delete all consents', cancel: "No don't delete them" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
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

            },
        });

    return (
        <>
            <form onSubmit={form.onSubmit(updatePersonal)}>
                <Fieldset legend="Customize account">
                    <Stack>
                        <Group gap={64}>
                            <TextInput
                                w={"30%"}
                                label="Username"
                                key={form.key('username')}
                                {...form.getInputProps('username')}
                            />
                            <Group justify="flex-start" pt={10}>
                                <Avatar
                                    size={"lg"}
                                    name={getUserName(user!)}
                                    src={base64Image(avatar)}
                                />
                                <PhotoFieldSecondary setFile={acceptFile} form={form} />
                            </Group>
                        </Group>
                        <TextInput
                            w={"30%"}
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

            <form onSubmit={form.onSubmit(updateEmail)}>
                <Fieldset legend="Change email">
                    <Alert
                        my={20}
                        radius="md" variant="light" color="yellow" title="Warning" icon={<IconInfoTriangle />}>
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

            <Fieldset legend="Danger zone"
                styles={{
                    root: { borderColor: '#cf1e1e' },
                    legend: { color: '#e03131' },
                }}
            >
                <Group justify="space-between">
                    <Button onClick={() => openDeleteAccountModal()} variant="filled" color="red">Delete account</Button>
                    <Button onClick={() => openDeleteConsentsModal()} variant="outline" color="red">Purge consents</Button>
                    <Button onClick={() => openDeleteProfilesModal()} variant="outline" color="red">Purge profiles</Button>
                </Group>
            </Fieldset>



        </>
    )
}


