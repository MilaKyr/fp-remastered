import { Button, Group, Stack, Tabs, TextInput, Title, useComputedColorScheme } from "@mantine/core";
import { BashIcon, NodeIcon, PythonIcon, RustIcon } from "./DevIcons";
import { CodeHighlight } from "@mantine/code-highlight";
import { refreshCurl, refreshJs, refreshPython, refreshRust } from "@/app/business/dashboard/codeExamples";
import { isNotEmpty, useForm } from "@mantine/form";
import { ClientContext } from "@/app/contexts";
import React from "react";
import * as jose from 'jose'
import { notifications } from "@mantine/notifications";


export const RefreshTabs = (props: {
    secret: string | undefined
    authMethod: string,
    onCheck: (values: string) => void,
}) => {
    const me = React.useContext(ClientContext);
    const [rootRef, setRootRef] = React.useState<HTMLDivElement | null>(null);
    const [controlsRefs, setControlsRefs] = React.useState<Record<string, HTMLButtonElement | null>>({});
    const [value, setValue] = React.useState<string | null>('1');
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })

    const setControlRef = (index: string) => (node: HTMLButtonElement) => {
        controlsRefs[index] = node;
        setControlsRefs(controlsRefs);
    };


    const onRefresh = async () => {
        let errors = form.validate();
        if (errors.hasErrors) {
            return;
        };

        const values = form.getValues();
        if (me && props.secret) {
            const body = new URLSearchParams();
            body.set("refresh_token", values.token);
            body.set("grant_type", "refresh_token");
            if (props.authMethod === "Secret Basic") {
                const auth = Buffer.from(`${me.id}:${props.secret}`, 'binary').toString('base64');
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token`,
                    {
                        method: "POST",
                        headers: {
                            "Authorization": `Basic ${auth}`,
                        },
                        body: body,
                    }
                );
                let response = await req.json();
                props.onCheck(JSON.stringify(response, null, 2));
            } else if (props.authMethod === "Secret POST") {
                body.set("client_id", me.id);
                body.set("client_secret", props.secret);
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token`,
                    {
                        method: "POST",
                        body: body
                    }
                );

                let response = await req.json();
                props.onCheck(JSON.stringify(response, null, 2));
            } else if (props.authMethod === "Secret JWT") {
                
                const jwt = await new jose.SignJWT({ 'jti': (Math.random() + 1).toString(36).substring(7) })
                    .setProtectedHeader({ alg: 'HS256' })
                    .setIssuer(me.id)
                    .setAudience(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token`)
                    .setExpirationTime('2h')
                    .setSubject(me.id)
                    .sign(new TextEncoder().encode(props.secret))
                body.set("client_id", me.id);
                body.set("client_assertion", jwt);
                body.set("client_assertion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer");
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token`,
                    {
                        method: "POST",
                        body: body
                    }
                );
                if (req.status === 400) {
                    form.setFieldError("token", "Invalid token");
                    return;
                } else if (req.status === 400) {
                    notifications.show({
                        title: "Ooops",
                        message: "Somethign went wrong. Try again in a few minutes",
                        color: "red"
                    });
                    return;
                }
                let response = await req.json();
                props.onCheck(JSON.stringify(response, null, 2));
            }
        }

    }

    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            token: '',
        },
        validate: {
            token: isNotEmpty("Cannot be empty")
        }
    });

    return (

        <Stack>
            <Title order={2}>Refresh access token</Title>
            {props.authMethod !== "Private JWT" && (
                <>
                    <form onSubmit={form.onSubmit(onRefresh)}>
                        <Group align="flex-end" justify="flex-start">

                            <TextInput
                                label="Refresh token"
                                key={form.key('token')}
                                {...form.getInputProps('token')}
                                placeholder="Your token goes here..."
                            />
                            <Button type={"submit"} >Refresh</Button>

                        </Group>
                    </form>


                    <Title order={5}> Or copy the code below...</Title> </>)}
            <Stack  mt={27}>
                <Tabs variant="pills" value={value} onChange={setValue} color={computedColorScheme === "dark" ? "#191919" : "#d8b122"}>
                    <Tabs.List ref={setRootRef} style={{
                        marginBottom: "var(--mantine-spacing-md)",
                        position: "relative"
                    }}>
                        <Tabs.Tab
                            leftSection={<BashIcon
                                hasColor={value === "1"}
                                size={14} aria-label="Bash logo" />}
                            value="1" ref={setControlRef('1')}
                        >
                            Curl
                        </Tabs.Tab>
                        <Tabs.Tab
                            leftSection={<NodeIcon
                                hasColor={value === "2"} size={14} aria-label="Node logo" />}
                            value="2" ref={setControlRef('2')}
                        >
                            Node.js
                        </Tabs.Tab>
                        <Tabs.Tab
                            leftSection={<PythonIcon hasColor={value === "3"} size={14} aria-label="Python logo" />}
                            value="3" ref={setControlRef('3')}
                        >
                            Python
                        </Tabs.Tab>

                        <Tabs.Tab
                            leftSection={<RustIcon hasColor={value === "4"} size={14} aria-label="Rust logo" />}
                            value="4" ref={setControlRef('4')}>
                            Rust
                        </Tabs.Tab>
                    </Tabs.List>

                    <Tabs.Panel value="1">
                        <CodeHighlight
                            code={refreshCurl(props.authMethod)}
                            language="shellscript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="2">
                        <CodeHighlight
                            code={refreshJs(props.authMethod)}
                            language="javascript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="3">
                        <CodeHighlight
                            code={refreshPython(props.authMethod)}
                            language="python"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="4">
                        <CodeHighlight
                            code={refreshRust(props.authMethod)}
                            language="rust"
                            radius="md" />
                    </Tabs.Panel>
                </Tabs>



            </Stack>

        </Stack>

    )
}