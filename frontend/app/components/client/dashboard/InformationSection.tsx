import { Group, Stack, Title } from "@mantine/core"
import { TechInfoField } from "./TechInfoField"
import { AuthMethod } from "./AuthMethod"
import React from "react"
import { ClientContext } from "@/app/contexts"

export const InformationSection = (props: {
    secret: string,
    authMethod: string
}) => {

    const me = React.useContext(ClientContext);

    return (
        <Stack>
            <Title >Welcome, {me?.name}!</Title>
            <Group>
                <Stack>
                    <Title order={6}>Your Client ID</Title>
                    <TechInfoField text={me?.id || "Unknown"} />
                </Stack>

            {props.authMethod !== "Private JWT" && 
                <Stack>
                    <Title order={6}>Your Client Secret</Title>
                    <TechInfoField text={props.secret} />
                </Stack>}
                
            </Group>

            <AuthMethod authMethod={props.authMethod} />
        </Stack>
    )
}