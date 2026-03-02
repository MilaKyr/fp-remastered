import { Avatar, Button, Group, Stack, Table, Text, Title } from "@mantine/core"
import { ClaimStructure, Client, getSharedClaims, revokeConsent, SharedProfileAPI } from "@/app/(auth)/utils"
import { UseFormReturnType } from "@mantine/form"
import { SharedClaims } from "@/app/components/consent/SharedData"
import { base64Image } from "@/app/components/utils";
import React from "react";
import { modals } from "@mantine/modals";
import { nprogress } from "@mantine/nprogress";
import { useParams } from "next/navigation";
import { decryptSharedProfile } from "@/app/actions/crypto";


const ShowPrevData = (props: {
    id: string,
    client: Client,
    selectedProfile: SharedProfileAPI,
}) => {

    const [profile, setProfile] = React.useState<SharedProfileAPI | undefined>();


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
                        <Text size="sm" c="dimmed">{props.scope.purpose}</Text>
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
                        <Table.Th></Table.Th>
                        <Table.Th ></Table.Th>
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
                                <Text size="sm" c="dimmed">{props.client.scopes.address.purpose}</Text>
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