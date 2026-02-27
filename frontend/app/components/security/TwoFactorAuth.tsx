import React from "react"
import { Button, Stack, Title, Text, Group, PinInput, Image, CopyButton, ActionIcon, Tooltip, FocusTrap, ScrollArea, Alert, useComputedColorScheme } from "@mantine/core";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { BluredModal } from "@/app/components/BluredModal";
import { useColorScheme, useDisclosure } from "@mantine/hooks";
import { disableOtp, enabledOtp, generateOtp, validateOtp, verifyOtp } from "@/app/(auth)/utils";
import { notifications } from "@mantine/notifications";
import { nprogress } from "@mantine/nprogress";
import { IconCheck, IconCircleNumber1Filled, IconCircleNumber2Filled, IconCircleNumber3Filled, IconCopy, IconInfoTriangle } from "@tabler/icons-react";
import QRCode from 'qrcode';
import { modals } from "@mantine/modals";

const CodesModal = (props: {
    opened: boolean,
    onClose: () => void,
    codes: string[]
}) => {

    const downloadFile = () => {
        const link = document.createElement("a");
        const file = new Blob([props.codes.join("\n")], { type: "text/plain" });
        link.href = URL.createObjectURL(file);
        link.download = `recovery-codes-nooneclick.txt`;
        document.body.appendChild(link);
        link.click();
    }

    return (
        <BluredModal
            title={"Recovery codes"}
            opened={props.opened}
            onClose={props.onClose}
            children={
                <ScrollArea>
                    <Alert my={18} radius="md" variant="light" color="red" title="Important" icon={<IconInfoTriangle />}>
                        Please, save the recovery codes you see below. This is the only time you will be able to do that. <br />
                        <strong>Those codes are single-use only.</strong>
                    </Alert>
                    <Stack gap={5} style={{ borderRadius: 5, padding: 10, backgroundColor: "#ced4da1e" }}>
                        {props.codes.map((code) => (
                            <Text key={code}>{code}</Text>
                        ))}
                    </Stack>
                    <Group justify="space-between" py={12}>
                        <CopyButton value={props.codes.join("\n")}>
                            {({ copied, copy }) => (
                                <Button variant="outline" color={copied ? 'teal' : 'blue'} onClick={copy}>
                                    {copied ? 'Copied' : 'Copy codes'}
                                </Button>
                            )}
                        </CopyButton>
                        <Button onClick={downloadFile} > Download .txt</Button>
                    </Group>
                </ScrollArea>
            }
        />
    )
}

const QRCodeModal = (props: {
    opened: boolean,
    onClose: () => void,
    setBtn: () => void,
}) => {
    const [code, setCode] = React.useState('');
    const [codes, setCodes] = React.useState<string[]>([]);
    const [qrCode, setQrCode] = React.useState('');
    const [isLoadind, setLoading] = React.useState(true);
    const [secret, setSecret] = React.useState('');
    const [showCodes, { open: openCodes, close: closeCodes }] = useDisclosure();

    async function generateQRcode(url: string) {
        const qrDataURL = await QRCode.toDataURL(url, {
            width: 200,
            margin: 2,
            color: {
                dark: '#000000',
                light: '#ffffff',
            },
            errorCorrectionLevel: 'M',
        })
        setQrCode(qrDataURL);

    }

    async function confirm() {
        nprogress.start();
        try {
            let codes = await verifyOtp(code);
            setCodes(codes);
            notifications.show({
                color: 'green',
                title: 'Two-Factor authentication (2FA) enabled!',
                message: 'You\'ll be asked for code next time you log in',
            });
            openCodes();
        } catch (error) {
            notifications.show({
                color: 'red',
                title: 'Oops!',
                message: 'Something went wrong. Try again in a few minutes...',
            });
        } finally {
            nprogress.complete();
            props.onClose();
            props.setBtn()
        }
    }

    React.useEffect(() => {
        async function init() {
            let config = await generateOtp();
            generateQRcode(config.url);
            setSecret(config.secret);
            setLoading(false);
        }
        init();
    }, [])

    if (isLoadind) return <LoadingOverlay />

    return (
        <>
            <CodesModal codes={codes} opened={showCodes} onClose={closeCodes} />
            <BluredModal
                title={"Two-Factor Authentication (2FA)"}
                opened={props.opened}
                onClose={props.onClose}
                children={
                    <>
                        <Text size="sm">Each time you log in, in addition to your password, you'll be asked to provide a one-time code generated by your authenticator app.</Text>
                        <Stack py={12} gap={24}>
                            <Stack gap={3}>
                                <Group gap={4}>
                                    <IconCircleNumber1Filled /><Text>Install authenticator app on your smartphone</Text>
                                </Group>
                                <Stack pl={27}>
                                    <Text size="sm" c="dimmed">This can be Google Authenticator or Authy.</Text>
                                </Stack>

                            </Stack>

                            <Stack gap={3}>
                                <Group gap={4}>
                                    <IconCircleNumber2Filled /><Text>Scan the QR code</Text>
                                </Group>
                                <Group justify="space-between">
                                    <Stack justify="flex-start" align="flex-start" p={12}>
                                        <Image
                                            h={250}
                                            w="auto"
                                            fit="contain"
                                            radius="md"
                                            src={qrCode}
                                        />
                                        <Stack gap={6} style={{ borderRadius: 5, padding: 10, backgroundColor: "#ced4da1e" }}>
                                            <Text>Can't scan QR code?</Text>
                                            <Text c="dimmed" size="sm">Enter this secret instead:</Text>
                                            <Group gap={2}>
                                                <Text size="sm">{secret}</Text>
                                                <CopyButton value={secret} timeout={2000}>
                                                    {({ copied, copy }) => (
                                                        <Tooltip label={copied ? 'Copied' : 'Copy'} withArrow position="right">
                                                            <ActionIcon color={copied ? 'teal' : 'gray'} variant="subtle" onClick={copy}>
                                                                {copied ? <IconCheck size={16} /> : <IconCopy size={16} />}
                                                            </ActionIcon>
                                                        </Tooltip>
                                                    )}
                                                </CopyButton>
                                            </Group>

                                        </Stack>
                                    </Stack>
                                </Group>


                            </Stack>

                            <Stack gap={3}>
                                <Group gap={4}>
                                    <IconCircleNumber3Filled /><Text>Enter verification code</Text>
                                </Group>
                                <Stack pl={27}>
                                    <Text size="sm" c="dimmed">Enter the 6-digit code you see in your authenticator app.</Text>
                                </Stack>
                                <FocusTrap active={true}>
                                    <PinInput onChange={setCode} pl={27} pt={12} type={"number"} length={6} />
                                </FocusTrap>
                            </Stack>

                        </Stack>
                        <Group justify="flex-end" pt={12}>
                            <Button onClick={confirm}>Confirm</Button>

                        </Group>
                    </>
                }
            />
        </>
    )
}

export const TwoFactorAuthenticationTab = () => {
    const [enabled, setEnabled] = React.useState(false);
    const [isLoading, setLoading] = React.useState(true);
    const [showSetup, { open, close }] = useDisclosure();
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    let code = React.useRef("");

    async function init() {
        const enabled = await enabledOtp();
        setEnabled(enabled.on);
        setLoading(false);
    }

    React.useEffect(() => {
        init();
    }, []);


    const open2FaModal = () =>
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
                            <PinInput onChange={(value) => code.current = value} type={"number"} length={6}/>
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
                        await disableOtp();
                        notifications.show({
                            color: 'green',
                            title: 'Two-Factor authentication (2FA) is disabled!',
                            message: 'You wont be asked for code next time you log in',
                        });
                        setEnabled(false);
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
                } finally {
                    nprogress.complete();
                    await init();
                }

            },
        });


    if (isLoading) return <LoadingOverlay />
    return (
        <>
            <QRCodeModal setBtn={() => setEnabled(true)} opened={showSetup} onClose={close} />
            <Stack justify="center" align="flex-start" py={24}>
                <Text>{enabled ? "Two-Factor Authentication is enabled. You can disable it at any time." : "Secure your account with two-factor authentication."}</Text>
                <Button onClick={() => {
                    if (enabled) {
                        open2FaModal()
                    } else {
                        open();
                    }
                }}
                    color={enabled ? computedColorScheme === "light" ? "#c92a2a" : "red" : "blue"}
                    autoContrast
                >{enabled ? "Disable" : "Enable"}</Button>
            </Stack>
        </>
    )
}