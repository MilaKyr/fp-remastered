import { Stack, Group, Text } from "@mantine/core"
import { IconCircleNumber2Filled } from "@tabler/icons-react"
import { ClaimsTable } from "@/app/components/consent/ClaimsTable"
import { ApiProfile } from "@/app/components/profiles/types"
import { Client } from "@/app/(auth)/utils"

export const DataSelection = (props: {
    client: Client,
    selectedProfile: ApiProfile,
    selectedClaims: Set<string>,
    setSelectedClaims: (claims: Set<string>) => void,
}) => {
    return (
        <>
            <Stack gap={1}>
                <Group gap={2} >
                    <IconCircleNumber2Filled color="gray" />
                    <Text size="lg">Select data to share</Text>
                </Group>
                <Text pl={25} c="dimmed" size="sm">What would you like to share with {props.client.rp.name}</Text>
            </Stack>
            <ClaimsTable
                setSelectedClaims={props.setSelectedClaims}
                selectedProfile={props.selectedProfile}
                scopes={props.client.scopes}
                selectedClaims={props.selectedClaims}
                clientName={props.client.rp.name} />
        </>
    )
}