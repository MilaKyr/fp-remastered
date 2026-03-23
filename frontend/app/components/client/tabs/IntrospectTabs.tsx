'use client';

import React from "react";
import { Stack, Select, Title, Group, Tabs, Button, TextInput, useComputedColorScheme } from "@mantine/core";
import { CodeHighlight } from "@mantine/code-highlight";
import { pythonCode, rustCode, jsCode, curlCode } from "../../../business/dashboard/codeExamples";
import { BashIcon, PythonIcon, NodeIcon, RustIcon } from "../DevIcons";
import { isNotEmpty, useForm } from "@mantine/form";
import { ClientContext } from "@/app/contexts";
import * as jose from 'jose'

/**
 * Tab for the intropect endpoint
 * @param secret RP's secret
 * @param authMethod RP's authentication method
 * @param onCheck function on form submit
 */
export function IntrospectTabs(props: {
    secret: string | undefined
    authMethod: string,
    onCheck: (values: string) => void,
}) {
    // RP's context
    const me = React.useContext(ClientContext);
    // root reference in the tabs
    const [rootRef, setRootRef] = React.useState<HTMLDivElement | null>(null);
    // cotrol references in the tabs
    const [controlsRefs, setControlsRefs] = React.useState<Record<string, HTMLButtonElement | null>>({});
    // current active tab
    const [value, setValue] = React.useState<string | null>('1');
    // color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    // set control reference node
    const setControlRef = (index: string) => (node: HTMLButtonElement) => {
        controlsRefs[index] = node;
        setControlsRefs(controlsRefs);
    };

    // Submit form to intropect endpoint
    const onIntrospect = async () => {
        // check if form is valid
        const validResults = form.validate();
        if (validResults.hasErrors) {
            return;
        };
        const values = form.getValues();
        // if RP's context is present and secret exists
        if (me && props.secret) {
            const body = new URLSearchParams();
            body.set("token", values.token);
            body.set("token_type", values.token_type);
            let response;
            // Send request with based on the authenticator method
            if (props.authMethod === "Secret Basic") {
                // Send with secret basic authentication
                const auth = Buffer.from(`${me.id}:${props.secret}`, 'binary').toString('base64');
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/introspect`,
                    {
                        method: "POST",
                        headers: {
                            "Authorization": `Basic ${auth}`,
                        },
                        body: body
                    }
                );
                response = await req.json();
            } else if (props.authMethod === "Secret POST") {
                // Send with credentials in the POST body
                body.set("client_id", me.id);
                body.set("client_secret", props.secret);
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/introspect`,
                    {
                        method: "POST",
                        body: body
                    }
                );

                response = await req.json();
            } else if (props.authMethod === "Secret JWT") {
                // Send as assertion, JWT signed with secret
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
                const req = await fetch(`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/introspect`,
                    {
                        method: "POST",
                        body: body
                    }
                );
                response = await req.json();
            }
            props.onCheck(JSON.stringify(response, null, 2));
        }

    }

    // Intropect form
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
        <Stack>
            <Title order={2}>Introspect your token</Title>
            {props.authMethod !== "Private JWT" && (
                <>
                    <form onSubmit={form.onSubmit(onIntrospect)}>
                        <Group align="flex-start">

                            <TextInput
                                label="Token"
                                key={form.key('token')}
                                {...form.getInputProps('token')}
                                placeholder="Your token goes here..."
                            />
                            <Group align="flex-end">

                                <Select
                                    label="Type"
                                    defaultValue={"Access"}
                                    key={form.key('token_type')}
                                    {...form.getInputProps('token_type')}
                                    data={["Access", "Refresh"]} />

                                <Button type={"submit"} >Check</Button>

                            </Group>

                        </Group>
                    </form>
                    <Title order={5}> Or copy the code below...</Title> </>)}
            <Stack>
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
                            code={curlCode("/introspect", props.authMethod)}
                            language="shellscript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="2">
                        <CodeHighlight
                            code={jsCode("/introspect", props.authMethod)}
                            language="javascript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="3">
                        <CodeHighlight
                            code={pythonCode("/introspect", props.authMethod)}
                            language="python"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="4">
                        <CodeHighlight
                            code={rustCode("/introspect", props.authMethod)}
                            language="rust"
                            radius="md" />
                    </Tabs.Panel>
                </Tabs>
            </Stack>
        </Stack>
    )
}