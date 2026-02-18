import { Stack, Table, Text, Checkbox, Avatar, Tooltip} from "@mantine/core";
import { ApiProfile } from "@/app/components/profiles/types";
import { ClaimStructure, ClientClaims, SharedProfileAPI } from "@/app/(auth)/utils";
import React from "react";
import { UseFormReturnType } from "@mantine/form";

export const SharedClaims = (props: {
    addressForm: UseFormReturnType<any>,
    clientName: string,
    selectedProfile: ApiProfile | SharedProfileAPI,
    scopes: ClientClaims,
    selectedClaims: Set<string>,
    setSelectedClaims: (claims: Set<string>) => void,
}) => {


    const onClick = (checked: boolean, name: string) => {
        let newSelected: Set<string> = new Set();
        if (checked) {
            newSelected = new Set([...props.selectedClaims, name]);
        } else {
            newSelected = new Set([...props.selectedClaims]);
            newSelected.delete(name);
        }
        props.setSelectedClaims(newSelected);

    }


    const Row = (props: {
        disabled: boolean,
        scope: ClaimStructure | undefined,
        name: string,
        checked: boolean,
        ProfileValue: React.ReactElement | undefined | null,
    }) => {
        if (!props.scope) {
            return null;
        }
        let nameKey = props.name.toLocaleLowerCase().replace(/ /g, "_");
        return (
            <Table.Tr >
                <Table.Td>
                    <Stack gap={1}>
                        <Text>{props.name}</Text>
                        <Text size="sm" c="dimmed">{props.scope.purpose}</Text>
                    </Stack>
                </Table.Td>
                {props.ProfileValue && <Table.Td>{props.ProfileValue}</Table.Td>}
                <Table.Td>
                    {
                        props.scope.optional ? (
                            <Checkbox
                                defaultChecked={props.checked}
                                disabled={!props.scope.optional || props.disabled}
                                onClick={(event) => onClick(event.currentTarget.checked, nameKey)}>
                            </Checkbox>
                        ) : (
                            <Tooltip label="This information is mandatory">
                                <Checkbox
                                    defaultChecked={!props.scope.optional}
                                    disabled={!props.scope.optional}
                                     onClick={(event) => onClick(event.currentTarget.checked, nameKey)}
                                    >
                                </Checkbox>
                            </Tooltip>
                        )
                    }

                </Table.Td>
            </Table.Tr>
        )
    }

    return (
        <>
            <Table highlightOnHover withRowBorders={false}>
                <Table.Thead>
                    <Table.Tr>
                        <Table.Th></Table.Th>
                        <Table.Th></Table.Th>
                        <Table.Th > </Table.Th>
                    </Table.Tr>
                </Table.Thead>
                <Table.Tbody>
                    <Row
                        scope={props.scopes.photo}
                        name="Photo"
                        checked={props.selectedClaims.has("photo") && props.selectedProfile?.photo !== undefined}
                        disabled={props.selectedProfile?.photo === undefined}
                        ProfileValue={props.selectedProfile && <Avatar src={props.selectedProfile?.photo?.value.startsWith("http") ? props.selectedProfile?.photo?.value : `data:image/jpeg;base64,${props.selectedProfile?.photo?.value}`} />}
                    />

                    <Row
                        scope={props.scopes.name}
                        name="Name"
                        checked={props.selectedClaims.has("name") && props.selectedProfile?.name !== undefined}
                        disabled={!props.selectedProfile?.name}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile?.name?.value}</Text>}
                    />

                    <Row
                        scope={props.scopes.surname}
                        name="Surname"
                        checked={props.selectedClaims.has("surname") && props.selectedProfile?.surname !== undefined}
                        disabled={!props.selectedProfile?.surname}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile?.surname?.value}</Text>}
                    />

                    <Row
                        scope={props.scopes.date_of_birth}
                        name="Date of birth"
                        checked={props.selectedClaims.has("date_of_birth") && props.selectedProfile?.date_of_birth !== undefined}
                        disabled={props.selectedProfile?.date_of_birth === undefined}
                        ProfileValue={(props.selectedProfile) && <Text>{props.selectedProfile.date_of_birth ? new Date(props.selectedProfile.date_of_birth?.value).toDateString() : undefined}</Text>}
                    />


                    <Row
                        scope={props.scopes.username}
                        name="Username"
                        checked={props.selectedClaims.has("username") && props.selectedProfile?.username !== undefined}
                        disabled={props.selectedProfile?.username === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile?.username?.value}</Text>}
                    />

                    <Row
                        scope={props.scopes.email}
                        name="Email"
                        checked={props.selectedClaims.has("email") && props.selectedProfile?.email !== undefined}
                        disabled={props.selectedProfile?.email === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.email?.value}</Text>}
                    />


                    {props?.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack gap={1}>
                                <Text>Address</Text>
                                <Text size="sm" c="dimmed">{props.scopes.address.purpose}</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }



                    {props?.scopes.address && props.selectedProfile.address?.value.country && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Country</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.country}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                key={props.addressForm.key('country')}
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                {...props.addressForm.getInputProps('country', { type: 'checkbox' })}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.scopes.address && props.selectedProfile.address?.value.city && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>City</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.city}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                key={props.addressForm.key('city')}
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                {...props.addressForm.getInputProps('city', { type: 'checkbox' })}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.scopes.address && props.selectedProfile.address?.value.street && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Street name</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.street}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                key={props.addressForm.key('street')}
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                {...props.addressForm.getInputProps('street', { type: 'checkbox' })}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.scopes.address && props.selectedProfile.address?.value.street_number && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Street number</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.street_number}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                key={props.addressForm.key('street_number')}
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                {...props.addressForm.getInputProps('street_number', { type: 'checkbox' })}
                                >
                                
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }
                </Table.Tbody>
            </Table>
        </>
    )
}