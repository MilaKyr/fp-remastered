import React from "react"
import { Button, Stack, Text, Group, PinInput, Image, Alert, useComputedColorScheme } from "@mantine/core";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { BluredModal } from "@/app/components/BluredModal";
import { useDisclosure } from "@mantine/hooks";
import { disableOtp, enabledOtp, generateOtp, validateOtp, verifyOtp } from "@/app/(auth)/utils";
import { notifications } from "@mantine/notifications";
import { nprogress } from "@mantine/nprogress";
import { IconCircleNumber1Filled, IconCircleNumber2Filled, IconCircleNumber3Filled, IconInfoTriangle } from "@tabler/icons-react";
import QRCode from 'qrcode';
import { modals } from "@mantine/modals";
import { CopyButton } from "../buttons/CopyButton";
import { MfaPinInput } from "../forms/fields/PinInputs";

/**
 * Modal with recovery codes
 * @param opened indicator is opened 
 * @param onClose function to call on close
 * @param codes list of codes to render
 */
const CodesModal = (props: {
    opened: boolean,
    onClose: () => void,
    codes: string[]
}) => {
    /**
     * Download recovery codes in .txt format
     */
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
                <>
                    <Alert my={18} radius="md" variant="light" color="red" title="Important" icon={<IconInfoTriangle aria-label="information icon" />}>
                        Please, save the recovery codes you see below. This is the only time you will be able to do that. <br />
                        <strong>Those codes are single-use only.</strong>
                    </Alert>
                    <Stack gap={5} style={{ borderRadius: 5, padding: 10, backgroundColor: "#ced4da1e" }}>
                        {props.codes.map((code) => (
                            <Text key={code}>{code}</Text>
                        ))}
                    </Stack>
                    <Group justify="space-between" py={12}>
                        <CopyButton value={props.codes.join("\n")} />
                        <Button onClick={downloadFile} > Download .txt</Button>
                    </Group>
                </>
            }
        />
    )
}

/**
 * Component that renders QR code for 2FA
 * @param opened indicator is opened 
 * @param onClose function to call on close
 * @param setBtn sets main button to true
 */
const QRCodeModal = (props: {
    opened: boolean,
    onClose: () => void,
    setBtn: () => void,
}) => {
    // code form authenticator application
    const [code, setCode] = React.useState('');
    // recovery codes
    const [codes, setCodes] = React.useState<string[]>([]);
    // QR code
    const [qrCode, setQrCode] = React.useState('');
    // indicator if QR code is generating
    const [isLoadind, setLoading] = React.useState(true);
    // secret for 2FA
    const [secret, setSecret] = React.useState('');
    // indicator if show revovery codes
    const [showCodes, { open: openCodes, close: closeCodes }] = useDisclosure();
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // appropriate gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057"

    /**
     * Generates the QR code
     * @param url url to encode into QR code
     */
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

    // Cconfirm 2FA with code from authenticator app
    // On success, open modal with recovery codes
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
            props.setBtn()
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

    // loading overlay  during data fetching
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
                                    <IconCircleNumber1Filled aria-label="Step 1 icon" /><Text>Install authenticator app on your smartphone</Text>
                                </Group>
                                <Stack pl={27}>
                                    <Text size="sm" c={dimmed}>This can be Google Authenticator or Authy.</Text>
                                </Stack>

                            </Stack>

                            <Stack gap={3}>
                                <Group gap={4}>
                                    <IconCircleNumber2Filled aria-label="Step 2" /><Text>Scan the QR code</Text>
                                </Group>
                                <Group justify="space-between">
                                    <Stack justify="flex-start" align="flex-start" p={12}>
                                        <Image
                                            alt="QR code"
                                            h={250}
                                            w="auto"
                                            fit="contain"
                                            radius="md"
                                            src={qrCode}
                                        />
                                        <Stack gap={6} style={{ borderRadius: 5, padding: 10, backgroundColor: "#ced4da1e" }}>
                                            <Text>Can't scan QR code?</Text>
                                            <Text c={computedColorScheme === "dark" ? "#adb5bd" : "#495057"} size="sm">Enter this secret instead:</Text>
                                            <Stack hiddenFrom="sm">
                                                <CopyButton value={secret} />
                                                <Text style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }} size="sm">{secret}</Text>
                                            </Stack>
                                            <Group gap={2} visibleFrom="sm">
                                                <Text size="sm">{secret}</Text>
                                                <CopyButton value={secret} />
                                            </Group>

                                        </Stack>
                                    </Stack>
                                </Group>


                            </Stack>
                            <Stack gap={3}>
                                <Group gap={4}>
                                    <IconCircleNumber3Filled aria-label="Step 3" /><Text>Enter verification code</Text>
                                </Group>
                                <Stack pl={27}>
                                    <Text size="sm" c={dimmed}>Enter the 6-digit code you see in your authenticator app.</Text>
                                </Stack>
                                <MfaPinInput length={6} onChange={setCode} pl={27} pt={12} />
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

/**
 * 2FA component
 */
export const TwoFactorAuthenticationTab = () => {
    // indicator if 2FA is enabled
    const [enabled, setEnabled] = React.useState(false);
    // indicator if data fetching is completed
    const [isLoading, setLoading] = React.useState(true);
    // indicator if modal with 2FA setup should be visible
    const [showSetup, { open, close }] = useDisclosure();
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // current code
    let code = React.useRef("");

    // Checks if OTP is already enabled
    async function init() {
        const enabled = await enabledOtp();
        setEnabled(enabled.on);
        setLoading(false);
    }

    React.useEffect(() => {
        init();
    }, []);


    // 2FA modal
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
                        <PinInput autoFocus={true} onChange={(value) => code.current = value} type={"number"} length={6} />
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

    // loading oberlay during data fetching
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