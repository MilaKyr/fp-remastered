import { Text, ActionIcon, Group, Button, TextInput, Select, Tooltip, Switch, Stack, Alert, useComputedColorScheme, Fieldset } from "@mantine/core";
import { UseFormReturnType } from "@mantine/form";
import { randomId } from "@mantine/hooks";
import { IconExclamationCircle, IconTrash } from "@tabler/icons-react";
import React from "react";

// Cliams form information
interface ClaimsForm {
    name: string,
    purpose: string,
    mandatory: boolean,
    key: string
}

// Claims group
interface ClaimsGroup {
    group: string,
    items: { label: string, value: string, disabled: boolean }[]
}

/**
 * Disables the used claims. 
 * @param selectedClaims set of selected claim names
 * @returns set of claims with changed 'disabled' attribute
 */
const disableUsedClaims = (selectedClaims: Set<string>): ClaimsGroup[] => {
    let newClaims = [...claims]
    for (let i = 0; i < newClaims.length; i++) {
        let group = newClaims[i];
        for (let j = 0; j < group.items.length; j++) {
            if (selectedClaims.has(group.items[j].value)) {
                group.items[j].disabled = true;
            }
        }
    }
    return newClaims;
}

/**
 * Constact claims available on the frontend, groups by theme
 */
const claims: ClaimsGroup[] = [
    {
        group: 'Personal information',
        items: [
            { label: "Title", value: "title", disabled: false },
            { label: "Photo", value: "photo", disabled: false },
            { label: 'Name', value: "name", disabled: false },
            { label: 'Surname', value: "surname", disabled: false },
            { label: "Username", value: "username", disabled: false },
            { label: "Gender", value: "gender", disabled: false },
            { label: "Date of birth", value: "date_of_birth", disabled: false },
        ]
    },
    {
        group: 'Professional', items: [
            { label: 'Occupation', value: "occupation", disabled: false },
            { label: 'Company', value: "company", disabled: false },
        ]
    },
    {
        group: 'Communication', items: [
            { label: 'Phone', value: "phone", disabled: false },
            { label: 'Email', value: "email", disabled: false },
            { label: "Address", value: "address", disabled: false },
        ]
    },
    {
        group: 'Open ID Connect', items: [
            { label: 'Open ID', value: "openid", disabled: false },
            { label: "Authorisation Time", value: "auth_time", disabled: false },
        ]
    },
]

/**
 * Claims component in the authentication process
 * @param form authorisation form 
 * @param usedClaims set of claims already declared
 * @param verificationStatus verification status
 * @returns 
 */
export const Claims = (props: {
    form: UseFormReturnType<{
        auth_method: string;
        claims: ClaimsForm[],
        public_key: string,
        redirect_urls: { address: string, key: string }[],
        confirmCheck: boolean
    }>,
    usedClaims: Set<string>,
    verificationStatus: string | undefined
}) => {
    // current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // current gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";
    // current claims with disabled attribute checked
    const [data, setData] = React.useState(disableUsedClaims(props.usedClaims));

    // Remove claim from the list
    // In addition, changes it's 'disabled' attribute to false
    const onRemoveClaim = (index: number) => {
        let available = props.form.getValues().claims[index].name;
        for (let i = 0; i < data.length; i++) {
            let group = data[i];
            for (let j = 0; j < group.items.length; j++) {
                if (group.items[j].value === available) {
                    group.items[j].disabled = false;
                }
            }
        }
        setData([...data]);
        props.form.removeListItem("claims", index);

    }

    // add new claim to the list
    const addNewClaim = () => {
        let selectedClaims = new Set(props.form.getValues().claims.map((item) => item.name));
        setData([...disableUsedClaims(selectedClaims)]);
        props.form.insertListItem('claims', { name: '', purpose: '', mandatory: false, key: randomId() });
    }

    // claims to render
    const claims = props.form.getValues().claims.map((item) => item.key);

    return (
        <>
            <Text size="sm" c={dimmed}>Add the claims you want to have access to. The purpose will be visible to the user.</Text>
            <Stack py={24}>
                {props.verificationStatus === "Verified" && (
                    <Alert variant="light" color="yellow" title="Be aware!" icon={<IconExclamationCircle aria-label="Important information icon" />}
                    >By adding or modifing any of the scopes, we'll start the verification process again.</Alert>
                )}

            </Stack>
            <Stack w={"100%"} >
                {claims.map((id, index) => (
                    <Fieldset key={index} legend={`${claims[index]}`} styles={{
                        root: { borderColor: "transparent", padding: 0 },
                        legend: { color: "#242424" },
                    }}>
                        <Group key={id} align="end">
                            <Group gap={60} justify="space-between" align="center" >
                                <ActionIcon
                                    mt={20}
                                    onClick={() => onRemoveClaim(index)}
                                    variant="subtle"
                                    color="red">
                                    <IconTrash aria-label="Delete icon" />
                                </ActionIcon>

                                <Select
                                    comboboxProps={{ shadow: 'md' }}
                                    data={data}
                                    required label="Claim"
                                    key={props.form.key(`claims.${index}.name`)}
                                    {...props.form.getInputProps(`claims.${index}.name`)} />
                            </Group>

                            <TextInput required label="Purpose"
                                key={props.form.key(`claims.${index}.purpose`)}
                                {...props.form.getInputProps(`claims.${index}.purpose`)} />
                            <Tooltip label={props.form.getValues().claims[index].mandatory ? "You must provide justification in the documents" : "User can opt-out"} refProp="rootRef">
                                <Switch label="Mandatory"
                                    size="sm"
                                    labelPosition="left"
                                    key={props.form.key(`claims.${index}.mandatory`)}
                                    {...props.form.getInputProps(`claims.${index}.mandatory`, { type: "checkbox" })}
                                />
                            </Tooltip>
                        </Group>
                    </Fieldset>
                ))}
            </Stack>
            <Group py={24}>
                <Button
                    variant="outline"
                    onClick={addNewClaim}>
                    Add claim
                </Button>
            </Group>
        </>
    )
}
