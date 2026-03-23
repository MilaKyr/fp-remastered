import { Stack, Group, Text, useComputedColorScheme } from "@mantine/core"
import { IconCircleNumber2Filled } from "@tabler/icons-react"
import { ClaimsTable } from "@/app/components/consent/ClaimsTable"
import { ApiProfile } from "@/app/components/profiles/types"
import { Client } from "@/app/(auth)/utils"

/**
 * 
 * @param client RP's data
 * @param selectedProfile profile
 * @param selectedClaims set of selected claims
 * @param setSelectedClaims function execute when claim is selected
 * @returns 
 */
export const DataSelection = (props: {
    client: Client,
    selectedProfile: ApiProfile | undefined,
    selectedClaims: Set<string>,
    setSelectedClaims: (claims: Set<string>) => void,
}) => {
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    return (
        <>
            <Stack gap={1}>
                <Group gap={2} >
                    <IconCircleNumber2Filled color="gray" aria-label="Step 2" />
                    <Text size="lg">Select data to share</Text>
                </Group>
                <Text pl={25} c={dimmed} size="sm">What would you like to share with {props.client.rp.name}</Text>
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