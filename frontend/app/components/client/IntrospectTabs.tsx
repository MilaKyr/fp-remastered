'use client'
import React from "react";
import { Stack, Select, Title, Group, Tabs, Button, TextInput, FloatingIndicator } from "@mantine/core";
import { CodeHighlight } from "@mantine/code-highlight";
import { pythonCode, rustCode, jsCode, curlCode } from "../../business/dashboard/codeExamples";
import { BashIcon, PythonIcon, NodeIcon, RustIcon } from "./DevIcons";
import { useForm, UseFormReturnType } from "@mantine/form";
import { ClientContext } from "@/app/contexts";


export const IntrospectTabs = (props: {
    onCheck: () => void,
    form: UseFormReturnType<{token: string; token_type: string}>
}) => {
    const me = React.useContext(ClientContext);
    const [rootRef, setRootRef] = React.useState<HTMLDivElement | null>(null);
    const [controlsRefs, setControlsRefs] = React.useState<Record<string, HTMLButtonElement | null>>({});
    const [value, setValue] = React.useState<string | null>('1');

    const setControlRef = (index: string) => (node: HTMLButtonElement) => {
        controlsRefs[index] = node;
        setControlsRefs(controlsRefs);
    };


   

    return (
        <Stack>

            <Title order={2}>Introspect your token</Title>
            <form >
            <Group align="flex-end">

                <TextInput
                    label="Token"
                    key={props.form.key('token')}
                    {...props.form.getInputProps('token')}
                    placeholder="Your token goes here..."
                />
                <Select
                    label="Type"
                    defaultValue={"Access"}
                    key={props.form.key('token_type')}
                    {...props.form.getInputProps('token_type')}
                    data={["Access", "Refresh"]} />
                <Button onClick={props.onCheck} >Check</Button>
            </Group>
            </form>

            <Stack >
                <Title order={5}> Or copy the code below...</Title>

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
                            code={curlCode("/introspect", me!.credentials.authMethod)}
                            language="shellscript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="2">
                        <CodeHighlight
                            code={jsCode("/introspect", me!.credentials.authMethod)}
                            language="javascript"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="3">
                        <CodeHighlight
                            code={pythonCode("/introspect", me!.credentials.authMethod)}
                            language="python"
                            radius="md" />
                    </Tabs.Panel>
                    <Tabs.Panel value="4">
                        <CodeHighlight
                            code={rustCode("/introspect", me!.credentials.authMethod)}
                            language="rust"
                            radius="md" />
                    </Tabs.Panel>
                </Tabs>



            </Stack>

        </Stack>
    )
}