'use client'

import React from "react"
import { Stack, Overlay, Tabs, } from "@mantine/core"
import { VerificationStatus } from "@/app/business/types"
import { IntrospectTabs } from "../tabs/IntrospectTabs"
import { RevokeTabs } from "../tabs/RevokeTabs"
import { RefreshTabs } from "../tabs/RefreshTabs"


/**
 * Shows the code snippets and form to check endpoint on the Home page
 * @param authMethod: authentication method
 * @param onCheck: function to call when the form is submitted
 * @param secret: client's secret
 * @param verificationStatus: varification status
 * @param children elements to render
 * @returns 
 */
export function DevTools(props: {
    authMethod: string,
    onCheck: (response: string) => void,
    secret: string | undefined,
    verificationStatus: VerificationStatus,
    children: React.ReactElement
}) {

    // sets root element for tabs
    const [rootRef, setRootRef] = React.useState<HTMLDivElement | null>(null);
    // sets color references for each tab
    const [controlsRefs, setControlsRefs] = React.useState<Record<string, HTMLButtonElement | null>>({});
    // set current tab name
    const [value, setValue] = React.useState<string | null>('introspect');
    // sets color reference and return node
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