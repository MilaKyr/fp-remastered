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
import { UploadAvatar } from "@/app/components/DropZoneAvatar";

export default function RegistrationForm() {
    const [success, setSuccess] = React.useState<boolean>(false);


    const submit = async (
        values: { email: string; name: string; photo: string; }) => {
        nprogress.start();
        try {
            let status = await register(values.email, values.name, values.photo);
            if (status === "success") {
                setSuccess(true);
            }
        } catch {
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
            photo: ''
        },
        validateInputOnChange: true,
        validate: {
            email: isEmail('Invalid email'),
            photo: isNotEmpty("Please, provide logo"),
            name: isNotEmpty("Please, provide name"),
        },
    });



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

                                            <UploadAvatar form={form}/>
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

                                    <Group justify="center" grow mt="xl">
                                        <Button type="submit">Sign up</Button>
                                    </Group>

                                </Paper>



                        </form>
                    </>
                </Container>
            ) : <RegistrationEmail email={form.values.email} />}
        </>
    )
}