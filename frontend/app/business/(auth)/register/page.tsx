'use client'

import React from "react";
import { FaCheckCircle } from "react-icons/fa";
import {
    Button,
    Container,
    Group,
    Paper,
    PasswordInput,
    Text,
    TextInput,
    Title,
    Image,
    Stack,
    Avatar,
    Stepper
} from '@mantine/core';
import { useForm, isEmail } from '@mantine/form';
import Resizer from "react-image-file-resizer";
import { PhotoFieldSecondary } from "@/app/components/forms/fields/Personal";


export default function RegistrationForm() {
    const [success, setSuccess] = React.useState<boolean>(false);
    const [avatar, setAvatar] = React.useState<string>("");

    const [active, setActive] = React.useState(1);
    const nextStep = () => setActive((current) => (current < 3 ? current + 1 : current));
    const prevStep = () => setActive((current) => (current > 0 ? current - 1 : current));



    const submit = async (values: { email: string; password: string; confirmPassword: string; }) => {

    }


    const form = useForm({
        mode: 'controlled',
        onSubmitPreventDefault: 'always',
        initialValues: {
            email: '',
            name: '',
            public: '',
            private: '',
            logo: ''
        },
        validateInputOnChange: true,
        validate: {
            email: isEmail('Invalid email'),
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
                    <Stack py={24}>
                        <Group justify="center">
                            <Title ta="center" >Welcome to </Title><Image w={100} src={"/logoHorisontal-1.png"}></Image>
                        </Group>
                        <Text ta="center" size="sm" c="dimmed">We're thirlled you decided to do business with us!</Text>
                    </Stack>
                    <>

                        <Stepper active={active} onStepClick={setActive}>
                            <Stepper.Step label="Main information" description="Provide company name and email address">
                                <Container size={520} my={40}>
                                    <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
                                        <TextInput
                                            py={12}
                                            label="Name"
                                            placeholder="Noone.com"
                                            required
                                            radius="md"
                                            key={form.key('name')}
                                            {...form.getInputProps('name')} />
                                        <TextInput
                                            py={12}
                                            label="Company email"
                                            placeholder="you@noone.com"
                                            description={"On this address you'll recieve notifications about your application status"}
                                            required
                                            radius="md"
                                            key={form.key('email')}
                                            {...form.getInputProps('email')} />
                                    </Paper>
                                </Container>
                            </Stepper.Step>
                            <Stepper.Step label="Logo" description="Provide your company logo">
                                <Stack justify="flex-start" align="flex-start" pt={10}>
                                    <Avatar
                                        size={"lg"}
                                        name="Placeholder"
                                        src={`data:image/jpeg;base64,${avatar}`}
                                    />
                                    <PhotoFieldSecondary setFile={acceptFile} form={form} />
                                </Stack>
                            </Stepper.Step>

                            <Stepper.Step label="Finish" description="Generate keys">
                                <Container size={520} my={40}>
                                    <Paper withBorder shadow="sm" p={22} mt={30} radius="md">
                                        <PasswordInput
                                            description="Enter a 2048 bits public RSA key in PKCS#8 format"
                                            label="Public RSA key"
                                            placeholder="MIGfMA0GCSqGSIb3DQEBAQUAA4GNADCBi...."
                                            required mt="md"
                                            radius="md"
                                            key={form.key('public')}
                                            {...form.getInputProps('public')} />
                                        <PasswordInput
                                            label="Private RSA key"
                                            description="Enter a 2048 bits private RSA key in PKCS#8 format. Private key will be only used to check the public key, we don't store your private key!"
                                            placeholder="MIICdQIBADANBgkqhkiG9w0BAQE..."
                                            required mt="md"
                                            radius="md"
                                            key={form.key('private')}
                                            {...form.getInputProps('private')} />
                                    </Paper>
                                </Container>
                            </Stepper.Step>
                            <Stepper.Completed>
                                <></>
                            </Stepper.Completed>
                        </Stepper>

                        <Group justify="center" mt="xl">
                            <Button variant="default" onClick={prevStep}>Back</Button>
                            {active < 2 ? <Button onClick={nextStep}>Next step</Button> : <Button>Submit</Button>}
                        </Group>
                    </>
                </Container>
            ) : (

                <Stack align="center" justify="center" style={{ margin: 20 }}>

                    <Group gap={10}>
                        <FaCheckCircle size={32} color={"green"} />
                        <Text size={"xl"}>A link to activate your account has been emailed to the address provided.</Text>
                    </Group>

                </Stack>


            )}
        </>
    )
}