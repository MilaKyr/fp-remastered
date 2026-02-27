'use client'

import React from "react";
import {
    Button,
    Container,
    Group,
    Paper,
    Text,
    TextInput,
    Title,
    Stack,
    Avatar,
} from '@mantine/core';
import { useForm, isEmail, isNotEmpty } from '@mantine/form';
import Resizer from "react-image-file-resizer";
import { RegistrationEmail } from "@/app/components/RegistrationEmail";
import { IconPhoto, IconX, IconUpload, IconAsteriskSimple } from "@tabler/icons-react";
import { Dropzone, IMAGE_MIME_TYPE } from '@mantine/dropzone';
import { base64Image } from "@/app/components/utils";
import { nprogress } from "@mantine/nprogress";
import { register } from "../../requests";

export default function RegistrationForm() {
    const [success, setSuccess] = React.useState<boolean>(false);
    const [avatar, setAvatar] = React.useState<string | undefined>();


    const submit = async (
        values: { email: string; name: string; logo: string; }) => {
        nprogress.start();
        try {
            let status = await register(values.email, values.name, values.logo);
            if (status === "success") {
                setSuccess(true);
            }
        } catch  {
            form.setErrors({
                email: "Look like this company is already registered. Please, login instead",
                name: "Look like this company is already registered. Please, login instead"
            });
        } finally {
            nprogress.complete();
        }
    }


    const form = useForm({
        mode: 'controlled',
        onSubmitPreventDefault: 'always',
        initialValues: {
            email: '',
            name: '',
            logo: ''
        },
        validateInputOnChange: true,
        validate: {
            email: isEmail('Invalid email'),
            logo: isNotEmpty("Please, provide logo"),
            name: isNotEmpty("Please, provide name"),
        },
    });


    const acceptFile = async (file: File | null) => {
        if (file) {
            try {
                Resizer.imageFileResizer(file, 520, 520, "JPEG", 100, 0,
                    async (uri: string | File | Blob | ProgressEvent<FileReader>) => {
                        if (uri instanceof File) {
                            let buffer = await uri.arrayBuffer();
                            const imgBase64 = Buffer.from(buffer).toString("base64");
                            setAvatar(imgBase64);
                            form.setValues({ "logo": imgBase64 });
                        }
                        return;
                    },
                    "file", 54, 54);
            } catch (err) {
                return;
            }
        }
    }

    return (
        <>
            {!success ? (
                <Container size={"lg"} my={40}>
                    <Stack pt={24}>
                        <Group justify="center">
                            <Title ta="center" >Welcome to Noone!</Title>
                        </Group>
                        <Text ta="center" size="sm" c="dimmed">We're thirlled you decided to do business with us!</Text>
                    </Stack>
                    <>
                        <form onSubmit={form.onSubmit(submit)}>
                            <Container size={520} my={40}>

                                <Paper withBorder shadow="sm" p={22} mt={30} radius="md">

                                    <Group justify="space-between" align="center">

                                        <TextInput
                                            label="Company Legal Name"
                                            placeholder="Noone"
                                            required
                                            radius="md"
                                            key={form.key('name')}
                                            {...form.getInputProps('name')} />

                                        <Stack gap={3}>
                                            <Group gap={6} justify="flex-start" align="center">
                                                <Text size="sm">Company Logo</Text> <IconAsteriskSimple style={{ marginBottom: 2 }} color="#e03131" stroke={4} size={4.5} />
                                            </Group>

                                            <Dropzone
                                                multiple={false}
                                                w={70}
                                                h={70}
                                                p={0}
                                                m={0}
                                                radius={70}
                                                onDrop={(files) => acceptFile(files[0])}
                                                maxSize={5 * 1024 ** 2}
                                                accept={IMAGE_MIME_TYPE}
                                                key={form.key('logo')}
                                            >
                                                {
                                                    avatar ? (
                                                        <Stack>
                                                            <Avatar
                                                                w={70}
                                                                h={70}
                                                                src={base64Image(avatar)} />

                                                        </Stack>

                                                    ) : (

                                                        <Group pt={17} align="center" justify="center" gap="lg" style={{ pointerEvents: 'none' }}>
                                                            <Dropzone.Accept>
                                                                <IconUpload size={32} color="var(--mantine-color-blue-6)" stroke={1.5} />
                                                            </Dropzone.Accept>

                                                            <Dropzone.Reject>
                                                                <IconX size={32} color="var(--mantine-color-red-6)" stroke={1.5} />
                                                            </Dropzone.Reject>

                                                            <Dropzone.Idle>
                                                                <IconPhoto size={32} color="var(--mantine-color-dimmed)" stroke={1.5} />
                                                            </Dropzone.Idle>
                                                        </Group>

                                                    )
                                                }

                                            </Dropzone>
                                        </Stack>


                                    </Group>

                                    <TextInput
                                        my={12}
                                        label="Company Email"
                                        placeholder="you@noone.com"
                                        description={"This address will be used to notify you about your application status"}
                                        required
                                        radius="md"
                                        key={form.key('email')}
                                        {...form.getInputProps('email')} />


                                </Paper>

                            </Container>

                            <Group justify="center" mt="xl">
                                <Button type="submit">Register</Button>
                            </Group>
                        </form>
                    </>
                </Container>
            ) : <RegistrationEmail email={form.values.email} />}
        </>
    )
}