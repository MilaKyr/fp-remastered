'use client'

import React from "react"
import { Stack, Overlay, Tabs, } from "@mantine/core"
import { VerificationStatus } from "@/app/business/types"
import { IntrospectTabs } from "../IntrospectTabs"
import { RevokeTabs } from "../RevokeTabs"
import { RefreshTabs } from "../RefreshTabs"



export function DevTools(props: {
    authMethod: string,
    onCheck: (response: string) => void,
    secret: string | undefined,
    verificationStatus: VerificationStatus,
    children: React.ReactElement
}) {

    const [rootRef, setRootRef] = React.useState<HTMLDivElement | null>(null);
    const [controlsRefs, setControlsRefs] = React.useState<Record<string, HTMLButtonElement | null>>({});
    const [value, setValue] = React.useState<string | null>('introspect');

    const setControlRef = (index: string) => (node: HTMLButtonElement) => {
        controlsRefs[index] = node;
        setControlsRefs(controlsRefs);
    };



    return (
        <Stack>
            {
                props.verificationStatus !== "Verified" &&
                <Overlay
                    blur={3}
                    radius={15} p={15} color="#4442427e" backgroundOpacity={0.3}
                    children={props.children}
                >

                </Overlay>
            }

            <Stack my={24}>

                <Tabs color="teal" value={value} onChange={setValue}>
                    <Tabs.List ref={setRootRef} style={{
                        marginBottom: "var(--mantine-spacing-md)",
                        position: "relative"
                    }}>
                        <Tabs.Tab
                            value="introspect" ref={setControlRef('introspect')}>
                            Introspect
                        </Tabs.Tab>
                        <Tabs.Tab
                             color="blue"
                            value="refresh" ref={setControlRef('refresh')}>
                            Refresh
                        </Tabs.Tab>
                        <Tabs.Tab
                            color="red"
                            value="revoke" ref={setControlRef('revoke')}>
                            Revoke
                        </Tabs.Tab>
                    </Tabs.List>

                    <Tabs.Panel value="introspect">
                        <IntrospectTabs
                            secret={props.secret}
                            authMethod={props.authMethod}
                            onCheck={props.onCheck} />
                    </Tabs.Panel>
                     <Tabs.Panel value="refresh">
                        <RefreshTabs
                            secret={props.secret}
                            authMethod={props.authMethod}
                            onCheck={props.onCheck} />
                    </Tabs.Panel>
                    <Tabs.Panel value="revoke">
                        <RevokeTabs secret={props.secret} authMethod={props.authMethod} />
                    </Tabs.Panel>

                </Tabs>



            </Stack>

        </Stack>
    )
}