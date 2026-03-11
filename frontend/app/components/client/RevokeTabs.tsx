import React from "react";
import { Stack, Select, Title, Group, Tabs, Button, TextInput, FloatingIndicator, Text } from "@mantine/core";
import { CodeHighlight } from "@mantine/code-highlight";
import { pythonCode, rustCode, jsCode, curlCode } from "../../business/dashboard/codeExamples";
import { BashIcon, PythonIcon, NodeIcon, RustIcon } from "./DevIcons";
import { isNotEmpty, useForm } from "@mantine/form";
import { ClientContext } from "@/app/contexts";
import * as jose from 'jose'
import { notifications } from "@mantine/notifications";

export const RevokeTabs = (props: {
    secret: string | undefined,
    authMethod: string
}) => {
    const me = React.useContext(ClientContext);
    const [rootRef, setRootRef] = React.useState<HTMLDivElement | null>(null);
    const [controlsRefs, setControlsRefs] = React.useState<Record<string, HTMLButtonElement | null>>({});
    const [value, setValue] = React.useState<string | null>('1');

    const setControlRef = (index: string) => (node: HTMLButtonElement) => {
        controlsRefs[index] = node;
        setControlsRefs(controlsRefs);
    };

    const onRevoke = async () => {
        const validResults = form.validate();
        if (validResults.hasErrors) {
        }
        const values = form.getValues();
        if (me && props.secret) {
            if (props.authMethod === "Secret Basic") {

                const auth = Buffer.from(`${me.id}:${props.secret}`, 'binary').toString('base64');
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/revoke`,
                    {
                        method: "POST",
                        headers: {
                            "Content-Type": "application/json",
                            "Authorization": `Basic ${auth}`,
                        },
                        body: JSON.stringify({
                            token: values.token,
                            token_type: values.token_type,
                        }),
                    }
                );
                if (req.status === 200) {
                    notifications.show({
                        title: "Done!",
                        message: "Token revoked successfuly",
                        color: "teal"
                    });
                    return;
                   
                }
                notifications.show({
                        title: "Oops!",
                        message: "Something went wrong. Try again in a few minutes...",
                        color: "red"
                    });
                return;
            } else if (props.authMethod === "Secret POST") {
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/revoke`,
                    {
                        method: "POST",
                        headers: {
                            "Content-Type": "application/json",
                        },
                        body: JSON.stringify({
                            token: values.token,
                            token_type: values.token_type,
                            client_id: me.id,
                            client_secret: props.secret
                        }),
                    }
                );

                 if (req.status === 200) {
                    notifications.show({
                        title: "Done!",
                        message: "Token revoked successfuly",
                        color: "teal"
                    });
                    return;
                   
                }
                notifications.show({
                        title: "Oops!",
                        message: "Something went wrong. Try again in a few minutes...",
                        color: "red"
                    });
                return;
            } else if (props.authMethod === "Secret JWT") {
                const jwt = await new jose.SignJWT({ 'jti': (Math.random() + 1).toString(36).substring(7) })
                    .setProtectedHeader({ alg: 'HS256' })
                    .setIssuer(me.id)
                    .setAudience(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token`)
                    .setExpirationTime('2h')
                    .setSubject(me.id)
                    .sign(new TextEncoder().encode(props.secret))

                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/revoke`,
                    {
                        method: "POST",
                        headers: {
                            "Content-Type": "application/json",
                        },
                        body: JSON.stringify({
                            token: values.token,
                            token_type: values.token_type,
                            client_assertion: jwt,
                            client_id: me.id,
                            client_assertion_type: "urn:ietf:params:oauth:client-assertion-type:jwt-bearer"
                        }),
                    }
                );
                if (req.status === 200) {
                    notifications.show({
                        title: "Done!",
                        message: "Token revoked successfuly",
                        color: "teal"
                    });
                    return;
                   
                }
                notifications.show({
                        title: "Oops!",
                        message: "Something went wrong. Try again in a few minutes...",
                        color: "red"
                    });
            }
        }

    }

    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            token: '',
            token_type: '',
        },
        validate: {
            token: isNotEmpty("Cannot be empty")
        }
    });



    return (
        <Stack >
            <Stack gap={6}>
                <Title order={2}>Revoke your token</Title>
                <Text c="red" size="sm">This method is destructive!</Text>
            </Stack>

            {props.authMethod !== "Private JWT" && (
                <>
                    <form onSubmit={form.onSubmit(onRevoke)}>
                        <Group align="flex-start">

                            <TextInput
                                label="Token"
                                placeholder="Your token goes here..."
                                key={form.key('token')}
                                {...form.getInputProps('token')}
                            />
                            <Group align="flex-end">

                                <Select
                                    label="Type"
                                    defaultValue={"Access"}
                                    key={form.key('token_type')}
                                    {...form.getInputProps('token_type')}
                                    data={["Access", "Refresh"]} />
                                <Button type={"submit"}>Revoke</Button>

                            </Group>
                        </Group>
                    </form>

                    <Stack >
                        <Title order={5}> Or copy the code below...</Title>
                    </Stack>
                </>
            )}

            <Stack >

                <Tabs variant="none" value={value} onChange={setValue}>
                    <Tabs.List ref={setRootRef} style={{
                        marginBottom: "var(--mantine-spacing-md)",
                        position: "relative"
                    }}>
                        <Tabs.Tab
                            leftSection={<BashIcon
                                hasColor={value === "1"}
                                size={14} />}
                            value="1" ref={setControlRef('1')}
                            style={{
                                zIndex: 1, fontWeight: 500, transition: "color 100ms ease",
                                color: value === "1" ? "var(--mantine-color-black)" : "var(--mantine-color-gray-7)"
                            }}>
                            Curl
                        </Tabs.Tab>
                        <Tabs.Tab
                            leftSection={<NodeIcon
                                hasColor={value === "2"} size={14} />}
                            value="2" ref={setControlRef('2')}
                            style={{
                                zIndex: 1, fontWeight: 500, transition: "color 100ms ease",
                                color: value === "2" ? "var(--mantine-color-black)" : "var(--mantine-color-gray-7)"
                            }}>
                            Node.js
                        </Tabs.Tab>
                        <Tabs.Tab
                            leftSection={<PythonIcon hasColor={value === "3"} size={14} />}
                            value="3" ref={setControlRef('3')}
                            style={{
                                zIndex: 1, fontWeight: 500, transition: "color 100ms ease",
                                color: value === "3" ? "var(--mantine-color-black)" : "var(--mantine-color-gray-7)"
                            }}>
                            Python
                        </Tabs.Tab>

                        <Tabs.Tab
                            leftSection={<RustIcon hasColor={value === "4"} size={14} />}
                            value="4" ref={setControlRef('4')}
                            style={{
                                zIndex: 1, fontWeight: 500, transition: "color 100ms ease",
                                color: value === "4" ? "var(--mantine-color-black)" : "var(--mantine-color-gray-7)"
                            }}>
                            Rust
                        </Tabs.Tab>

                        <FloatingIndicator
                            target={value ? controlsRefs[value] : null}
                            parent={rootRef}
                            style={{
                                backgroundColor: "var(--mantine-color-white)",
                                borderRadius: "var(--mantine-radius-md)",
                                border: 1,
                                borderWidth: 1,
                                borderBlockStyle: "solid",
                                borderColor: "var(--mantine-color-gray-2)",
                                boxShadow: "var(--mantine-shadow-sm)"
                            }}
                        />
                    </Tabs.List>

                    <Tabs.Panel value="1">
                        <CodeHighlight
                            code={curlCode("/revoke", props.authMethod)}
                            language="shellscript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="2">
                        <CodeHighlight
                            code={jsCode("/revoke", props.authMethod)}
                            language="javascript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="3">
                        <CodeHighlight
                            code={pythonCode("/revoke", props.authMethod)}
                            language="python"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="4">
                        <CodeHighlight
                            code={rustCode("/revoke", props.authMethod)}
                            language="rust"
                            radius="md" />
                    </Tabs.Panel>
                </Tabs>



            </Stack>

        </Stack>
    )
}