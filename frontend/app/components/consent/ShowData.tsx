import { Avatar, Stack, Table, Text, Title, useComputedColorScheme } from "@mantine/core"
import { getSharedClaims  } from "@/app/(auth)/utils"
import { ClaimStructure, Client,SharedProfileAPI } from "@/app/components/types";
import { base64Image } from "@/app/components/utils";
import React from "react";
import { decryptSharedProfile } from "@/app/actions/crypto";

/**
 * Shows previously shared data
 * @param id consent ID
 * @param client RP's data
 * @param selectedProfile profile associated with consent
 */
const ShowPrevData = (props: {
    id: string,
    client: Client,
    selectedProfile: SharedProfileAPI,
}) => {
    // shared profile
    const [profile, setProfile] = React.useState<SharedProfileAPI | undefined>();
    // selected color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // appropriate gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    // initialises the data by fetching and decrypting profile
    async function init() {
        let profile = await getSharedClaims(props.id);
        const decrypted = await decryptSharedProfile(profile);
        if (decrypted) {
            setProfile(decrypted);
        }
    }

    React.useEffect(() => {
        init();
    }, [])

    /**
     * renders row in the table
     * @param scope shows scope's purpose 
     * @param name name of the claim
     * @param ProfileValue renders profile information
     */
    const Row = (props: {
        scope: ClaimStructure | undefined,
        name: string,
        ProfileValue: React.ReactElement | undefined | null,
    }) => {
        if (!props.scope) {
            return null;
        }

        return (
            <Table.Tr >
                <Table.Td>
                    <Stack gap={1}>
                        <Text>{props.name}</Text>
                        <Text size="sm" c={dimmed}>{props.scope.purpose}</Text>
                    </Stack>
                </Table.Td>
                {props.ProfileValue && <Table.Td>{props.ProfileValue}</Table.Td>}

            </Table.Tr>
        )
    }


    return (
        <>
            <Stack gap={1}>
                <Title order={3}>Shared profile details</Title>
            </Stack>
            <Table highlightOnHover withRowBorders={false}>
                <Table.Thead>
                    <Table.Tr>
                        <Table.Th aria-label="Scope name"/>
                        <Table.Th aria-label="Scope value"/>
                    </Table.Tr>
                </Table.Thead>
                <Table.Tbody>
                    <Row
                        scope={props.client.scopes.photo}
                        name="Photo"
                        ProfileValue={profile && profile?.photo && <Avatar src={base64Image(profile?.photo?.value)} />}
                    />

                    <Row
                        scope={props.client.scopes.title}
                        name="Title"
                        ProfileValue={profile && <Text>{profile?.title?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.name}
                        name="Name"
                        ProfileValue={profile && <Text>{profile?.name?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.surname}
                        name="Surname"
                        ProfileValue={profile && <Text>{profile?.surname?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.gender}
                        name="Gender"
                        ProfileValue={profile && <Text>{profile?.gender?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.date_of_birth}
                        name="Date of birth"
                        ProfileValue={(profile) && <Text>{profile.date_of_birth ? new Date(profile.date_of_birth?.value).toDateString() : undefined}</Text>}
                    />


                    <Row
                        scope={props.client.scopes.username}
                        name="Username"
                        ProfileValue={profile && <Text>{profile?.username?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.email}
                        name="Email"
                        ProfileValue={profile && <Text>{profile.email?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.occupation}
                        name="Occupation"
                        ProfileValue={profile && <Text>{profile.occupation?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.company}
                        name="Company"
                        ProfileValue={profile && <Text>{profile.company?.value}</Text>}
                    />

                    <Row
                        scope={props.client.scopes.phone}
                        name="Phone"
                        ProfileValue={profile && <Text>{profile.phone?.value}</Text>}
                    />

                    {props?.client.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack gap={1}>
                                <Text>Address</Text>
                                <Text size="sm" c={dimmed}>{props.client.scopes.address.purpose}</Text>
                            </Stack>
                        </Table.Td>
                        {profile && <Table.Td></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }



                    {props?.client.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Country</Text>
                            </Stack>
                        </Table.Td>
                        {profile && <Table.Td><Text>{profile.address?.value.country}</Text></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.client.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>City</Text>
                            </Stack>
                        </Table.Td>
                        {profile && <Table.Td><Text>{profile.address?.value.city}</Text></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.client.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Street name</Text>
                            </Stack>
                        </Table.Td>
                        {profile && <Table.Td><Text>{profile.address?.value.street}</Text></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.client.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Street number</Text>
                            </Stack>
                        </Table.Td>
                        {profile && <Table.Td><Text>{profile.address?.value.street_number}</Text></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }
                </Table.Tbody>
            </Table>
        </>
    )
}

export { ShowPrevData };