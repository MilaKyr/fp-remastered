import { hasLength, matchesField, useForm } from "@mantine/form"
import { Stack, PasswordInput, Group, Button, Space, Alert } from "@mantine/core";
import { PasswordStrength } from "@/app/components/password/PasswordStrength";
import { PasswordPwnd } from "@/app/components/password/PasswordPwnd";
import zxcvbn, { ZXCVBNResult } from "zxcvbn";
import React from "react";
import { UserContext } from "@/app/contexts";
import { getMasterKeyHash, reEncryptKeyWithPassword, validPassword } from "@/app/actions/crypto";
import { logout, logoutFrontend, updateCredentials } from "@/app/(auth)/utils";
import { IconInfoTriangle } from "@tabler/icons-react";
import { useRouter } from "next/navigation";
import { nprogress } from "@mantine/nprogress";

const PasswordTab = () => {
    const router = useRouter();
    const [passStrength, setPassStrength] = React.useState<ZXCVBNResult | undefined>();
    const user = React.useContext(UserContext);

    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            current: '',
            new: '',
            repeated: ''
        },
        validate: {
            new: hasLength({ min: 16 }, "Must be at least 16 chcracters long"),
            repeated: matchesField('new', 'Passwords are not the same'),
        }
    });

    const estimatePassStrength = () => {
        let pass = form.getValues().new;
        if (pass.length > 0) {
            const res = zxcvbn(pass);
            setPassStrength(res);
        }
    }

    const submit = async (values: { current: string, new: string, repeated: string }) => {
        nprogress.start();
        if (user) {
            let userKey = localStorage.getItem("userKey");
            if (userKey === null) {
                logout();
                nprogress.complete();
                router.push("/login?callbackUrl=/dashboard/settings/security");
                return;
            }
            const isValid = await validPassword(values.current, user.email);
            if (!isValid) {
                form.setErrors({ "current": "Invalid password" });
                nprogress.complete();
                return;
            }
            try {
                const masterKeyHash = await getMasterKeyHash(values.new, user.email);
                const encryptedSymKey = await reEncryptKeyWithPassword(values.current, values.new, user.email, userKey);
                await updateCredentials(user.email, masterKeyHash, encryptedSymKey);
            } finally {
                logoutFrontend();
                nprogress.complete();
                router.push("/login?callbackUrl=/dashboard/settings/security");
            }
        }
    }

    return (
        <>
            <Space h="xl" />
            <Alert
                my={20}
                radius="md" variant="light" color="yellow" title="Warning" icon={<IconInfoTriangle />}>
                Changing the password will log you out.
            </Alert>
            <form onSubmit={form.onSubmit(submit)}>
                <Stack gap={5} w={'50%'}>
                    <PasswordInput required label="Current password"

                        mt="md"
                        key={form.key('current')}
                        {...form.getInputProps('current')} />
                    <PasswordInput required label="New password"
                        description="Minimum 16 characters"
                        mt="md"
                        onMouseLeave={() => estimatePassStrength()}
                        key={form.key('new')}
                        {...form.getInputProps('new')} />
                    <PasswordStrength passwordStrength={passStrength} />
                    <PasswordInput required label="Repeat password" mt="md"
                        key={form.key('repeated')}
                        {...form.getInputProps('repeated')} />
                    <Space h="sm" />


                    <PasswordPwnd password={form.values.new} />
                    <Group justify="flex-end" align='center' pt={12}>
                        <Button type="submit">Save</Button></Group>


                </Stack>
            </form>
        </>
    )
}

export default PasswordTab;

