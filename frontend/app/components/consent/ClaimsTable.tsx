import { Stack, Table, Text, Checkbox, Avatar, Tooltip, useComputedColorScheme } from "@mantine/core";
import { ApiProfile } from "@/app/components/profiles/types";
import { ClaimStructure, ClientClaims } from "@/app/(auth)/utils";
import React from "react";

/**
 * Check which of the RP's claims are selected
 * @param selectedClaims 
 * @param scopes 
 * @returns 
 */
function checkSelected(selectedClaims: Set<string>, scopes: ClientClaims): boolean {
    for (const [key, value] of Object.entries(scopes)) {
        const lookup = key === "date_of_birth" ? "date of birth" : key;
        if (lookup === "address") {
            let allAddress = selectedClaims.has("address_country") &&
                selectedClaims.has("address_city") &&
                selectedClaims.has("address_street") &&
                selectedClaims.has("address_number");
            if (!allAddress && value.optional) {
                return false;
            }
        } else {
            if ((!selectedClaims.has(lookup)) && value.optional) {
                return false;
            }
        }

    }
    return true;
}

/**
 * Table that lists claims, their purpose and checkbox to be selected to share
 * @param clientName RP's name
 * @param selectedProfile selected profile
 * @param scopes RP's scopes
 * @param selectedClaims set of selected claims
 * @param setSelectedClaims function to run when claim is selected
 * @returns 
 */
export const ClaimsTable = (props: {
    clientName: string,
    selectedProfile: ApiProfile | undefined,
    scopes: ClientClaims,
    selectedClaims: Set<string>,
    setSelectedClaims: (claims: Set<string>) => void,
}) => {
    // main button to check/uncheck everything
    const [selectedAll, setSelectedAll] = React.useState(checkSelected(props.selectedClaims, props.scopes));
    // currentl color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // appropriate gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    // function to call when the checkbox is clicked
    const onClick = (checked: boolean, name: string) => {
        // if checkbox was checked
        if (checked) {
            // add new claim and update data
            let newselected = new Set([...props.selectedClaims, name]);
            props.setSelectedClaims(newselected);
            setSelectedAll(checkSelected(newselected, props.scopes));
        } else {
            // otherwise, remove the claim
            let newselected = new Set([...props.selectedClaims]);
            newselected.delete(name);
            props.setSelectedClaims(newselected);
            setSelectedAll(checkSelected(newselected, props.scopes));
        }
    }

    /**
     * Table row
     * @param disabled indicator if checkbox should be disabled. Checkbox is disabled only if profile doesn't have this information or
     * this information is required by RP
     * @param scope scope infromation
     * @param name scope name
     * @param checked indicator if the checkbox is checked
     * @param ProfileValue component to render when profile is selected
     * @returns 
     */
    const Row = (props: {
        disabled: boolean,
        scope: ClaimStructure | undefined,
        name: string,
        checked: boolean,
        ProfileValue: React.ReactElement | undefined | null,
    }) => {
        // if scope is null, return empty row
        if (!props.scope) {
            return null;
        }
        let nameKey = props.name.toLocaleLowerCase();
        return (
            <Table.Tr >
                <Table.Td>
                    <Stack gap={1}>
                        <Text>{props.name}</Text>
                        <Text size="sm" c={dimmed}>{props.scope.purpose}</Text>
                    </Stack>
                </Table.Td>
                {props.ProfileValue && <Table.Td>{props.ProfileValue}</Table.Td>}
                <Table.Td>
                    {
                        props.scope.optional ? (
                            <Checkbox
                                id={`Select ${props.name}`}
                                aria-label={`Select ${props.name}`}
                                defaultChecked={props.checked}
                                disabled={!props.scope.optional || props.disabled}
                                onClick={(event) => onClick(event.currentTarget.checked, nameKey)}>
                            </Checkbox>
                        ) : (
                            <Tooltip label="This information is mandatory">
                                <Checkbox
                                    aria-label="Mandatory"
                                    defaultChecked={!props.scope.optional}
                                    disabled={!props.scope.optional}
                                    onClick={(event) => onClick(event.currentTarget.checked, nameKey)}>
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
                        <Table.Th aria-label="Scope name" style={{ color: dimmed, fontSize: 10, fontWeight: 100 }}>Scope</Table.Th>
                        <Table.Th aria-label="Scope value" style={{ color: dimmed, fontSize: 10, fontWeight: 100 }}>Data you'll share</Table.Th>
                        <Table.Th >
                            {props.selectedProfile && (
                                <>
                                    <Tooltip label={selectedAll ? "Remove all" : "Select all"}>
                                        <Checkbox
                                            aria-label="Select all"
                                            checked={selectedAll}
                                            variant="transparent" onClick={() => {
                                                if (selectedAll) {
                                                    props.setSelectedClaims(new Set());
                                                } else {
                                                    const selectedClaims = new Set(
                                                        [...Object.keys(props.scopes), ...["address_country", "address_city",
                                                            "address_street", "address_number", "date of birth"
                                                        ]]
                                                    );
                                                    props.setSelectedClaims(selectedClaims);
                                                }
                                                setSelectedAll(!selectedAll);

                                            }}>

                                        </Checkbox>

                                    </Tooltip>
                                </>
                            )} </Table.Th>
                    </Table.Tr>
                </Table.Thead>
                <Table.Tbody>
                    <Row
                        scope={props.scopes.photo}
                        name="Photo"
                        checked={props.selectedClaims.has("photo") && props.selectedProfile?.photo !== undefined}
                        disabled={props.selectedProfile?.photo === undefined}
                        ProfileValue={props.selectedProfile && <Avatar id='avatar' alt="Avatar" src={props.selectedProfile?.photo?.value.startsWith("http") ?
                            props.selectedProfile?.photo?.value : `data:image/jpeg;base64,${props.selectedProfile?.photo?.value}`} />}
                    />

                    <Row
                        scope={props.scopes.title}
                        name="Title"
                        checked={props.selectedClaims.has("title") && props.selectedProfile?.title !== undefined}
                        disabled={props.selectedProfile?.title === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.title?.value}</Text>}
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
                        checked={props.selectedClaims.has("date of birth") && props.selectedProfile?.date_of_birth !== undefined}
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

                    <Row
                        scope={props.scopes.occupation}
                        name="Occupation"
                        checked={props.selectedClaims.has("occupation") && props.selectedProfile?.occupation !== undefined}
                        disabled={props.selectedProfile?.occupation === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.occupation?.value}</Text>}
                    />



                    <Row
                        scope={props.scopes.company}
                        name="Company"
                        checked={props.selectedClaims.has("company") && props.selectedProfile?.company !== undefined}
                        disabled={props.selectedProfile?.company === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.company?.value}</Text>}
                    />


                    <Row
                        scope={props.scopes.phone}
                        name="Phone"
                        checked={props.selectedClaims.has("phone") && props.selectedProfile?.phone !== undefined}
                        disabled={props.selectedProfile?.phone === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.phone?.value}</Text>}
                    />

                    <Row
                        scope={props.scopes.gender}
                        name="Gender"
                        checked={props.selectedClaims.has("gender") && props.selectedProfile?.gender !== undefined}
                        disabled={props.selectedProfile?.gender === undefined}
                        ProfileValue={props.selectedProfile && <Text>{props.selectedProfile.gender?.value}</Text>}
                    />


                    {props?.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack gap={1}>
                                <Text>Address</Text>
                                <Text size="sm" c={dimmed}>{props.scopes.address.purpose}</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td></Table.Td>}
                        <Table.Td>

                        </Table.Td>
                    </Table.Tr>
                    }



                    {props?.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Country</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.country}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                id="Select country"
                                aria-label="Select country"
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                checked={(!props.scopes.address.optional || props.selectedClaims.has("address_country")) && props.selectedProfile?.address !== undefined}
                                onClick={(event) => onClick(event.currentTarget.checked, "address_country")}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>City</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.city}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                id="Select city"
                                aria-label="Select city"
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                checked={(!props.scopes.address.optional || props.selectedClaims.has("address_city")) && props.selectedProfile?.address?.value?.city !== undefined}
                                onClick={(event) => onClick(event.currentTarget.checked, "address_city")}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Street name</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.street}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                id="Select street name"
                                aria-label="Select street name"
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                checked={(!props.scopes.address.optional || props.selectedClaims.has("address_street")) && props.selectedProfile?.address?.value?.street !== undefined}
                                onClick={(event) => onClick(event.currentTarget.checked, "address_street")}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }

                    {props?.scopes.address && <Table.Tr>
                        <Table.Td>
                            <Stack pl={15}>
                                <Text>Street number</Text>
                            </Stack>
                        </Table.Td>
                        {props.selectedProfile && <Table.Td><Text>{props.selectedProfile.address?.value.street_number}</Text></Table.Td>}
                        <Table.Td>
                            <Checkbox
                                id='Select street number'
                                aria-label="Select street number"
                                disabled={!props.scopes.address.optional || props.selectedProfile?.address === undefined}
                                checked={(!props.scopes.address.optional || props.selectedClaims.has("address_number")) && props.selectedProfile?.address?.value?.street_number !== undefined}
                                onClick={(event) => onClick(event.currentTarget.checked, "address_number")}>
                            </Checkbox>
                        </Table.Td>
                    </Table.Tr>
                    }
                </Table.Tbody>
            </Table>
        </>
    )
}