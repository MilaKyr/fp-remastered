import { Stack, Table, Text, Checkbox, Avatar, Tooltip, Title, Group, Button } from "@mantine/core";
import { ApiProfile } from "@/app/components/profiles/types";
import { ClaimStructure, ClientClaims, getSharedClaims, revokeConsent, SharedProfileAPI, updateConsent } from "@/app/(auth)/utils";
import React from "react";
import { formRootRule, useForm, UseFormReturnType } from "@mantine/form";
import { base64Image } from "@/app/components/utils";
import { decryptSharedProfile } from "@/app/actions/crypto";
import { nprogress } from "@mantine/nprogress";
import { modals } from "@mantine/modals";

export const SharedClaims = (props: {
    id: string,
    scopes: ClientClaims,
}) => {

    const revokeForm = useForm({
        mode: 'uncontrolled',
        initialValues: {
            photo: false,
            title: false,
            gender: false,
            name: false,
            surname: false,
            username: false,
            occupation: false,
            date_of_birth: false,
            company: false,
            email: false,
            phone: false,
        },
    })

    const addressForm = useForm({
        mode: "uncontrolled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            country: false,
            city: false,
            street: false,
            street_number: false
        }
    });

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

    const openRevokeConsentModal = () =>
        modals.openConfirmModal({
            title: 'Revoke consent',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete your consent? You'll be asked to grant consent again
                </Text>
            ),
            labels: { confirm: 'Delete my consent', cancel: "Cancel" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                nprogress.start();
                try {
                    await revokeConsent(props.id);
                } finally {
                    await init();
                }
                nprogress.complete();
            },
        });

    const revokeSelected = async () => {
        let toRemove = [];

        if (addressForm.values.country) {
            toRemove.push("country");
        }
        if (addressForm.values.city) {
            toRemove.push("city");
        }
        if (addressForm.values.street) {
            toRemove.push("street");
        }
        if (addressForm.values.street_number) {
            toRemove.push("street_number");
        }
        let selectedInForm = new Set();
        let revokedScopes: number[] = [];
        if (profile) {
            Object.entries(revokeForm.getValues()).forEach(([key, value]) => {
                if (value) {
                   selectedInForm.add(key);
                }   
            })
            Object.entries(profile).forEach(([key, value]) => {
                if (selectedInForm.has(key)) {
                   revokedScopes.push(value.id);
                }   
            })
            let status = await updateConsent(props.id, revokedScopes, toRemove);
            if (status === "success") {
                await init();
            }
        }
    }

    return (
        <>
            <Stack gap={1}>
                <Title order={3}>Shared profile details</Title>
                <Text size="sm" c="dimmed">Choose what to revoke or purge all.</Text>
            </Stack>
            <form onSubmit={revokeForm.onSubmit(revokeSelected)}>
                <Table highlightOnHover withRowBorders={false}>
                    <Table.Thead>
                        <Table.Tr>
                            <Table.Th></Table.Th>
                            <Table.Th></Table.Th>
                            <Table.Th > </Table.Th>
                        </Table.Tr>
                    </Table.Thead>
                    <Table.Tbody>
                        {profile?.photo && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Photo</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.photo.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Avatar src={base64Image(profile?.photo?.value)} /></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.photo.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('photo')}
                                                {...revokeForm.getInputProps('photo', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.title && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Title</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.title.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.title.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.title.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('title')}
                                                {...revokeForm.getInputProps('title', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.gender && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Gender</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.gender.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.gender.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.gender.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('gender')}
                                                {...revokeForm.getInputProps('gender', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}


                        {profile?.name && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Name</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.name.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.name.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.name.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('name')}
                                                {...revokeForm.getInputProps('name', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.surname && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Surname</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.surname.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.surname.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.surname.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('surname')}
                                                {...revokeForm.getInputProps('surname', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.date_of_birth && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Date of birth</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.date_of_birth.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.date_of_birth.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.date_of_birth.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('date_of_birth')}
                                                {...revokeForm.getInputProps('date_of_birth', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.username && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Username</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.username.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.username.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.username.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('username')}
                                                {...revokeForm.getInputProps('username', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.email && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Email</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.email.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.email.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.email.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('email')}
                                                {...revokeForm.getInputProps('email', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.occupation && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Occupation</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.occupation.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.occupation.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.occupation.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('occupation')}
                                                {...revokeForm.getInputProps('occupation', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.company && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Company</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.company.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.company.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.company.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('company')}
                                                {...revokeForm.getInputProps('company', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}

                        {profile?.phone && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Phone</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.phone.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.phone.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.phone.optional ? (
                                            <Checkbox
                                                key={revokeForm.key('phone')}
                                                {...revokeForm.getInputProps('phone', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    indeterminate
                                                    defaultChecked
                                                    disabled
                                                >
                                                </Checkbox>
                                            </Tooltip>
                                        )
                                    }

                                </Table.Td>
                            </Table.Tr>
                        )}


                        {props?.scopes.address && profile?.address && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Address</Text>
                                        <Text size="sm" c="dimmed">{props.scopes.address.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td></Table.Td>}
                                <Table.Td></Table.Td>
                            </Table.Tr>
                        )}

                        {props?.scopes.address && profile?.address?.value.country && <Table.Tr>
                            <Table.Td>
                                <Stack pl={15}>
                                    <Text>Country</Text>
                                </Stack>
                            </Table.Td>
                            {profile && <Table.Td><Text>{profile.address?.value.country}</Text></Table.Td>}
                            <Table.Td>
                                {
                                    props.scopes.address.optional ? (
                                        <Checkbox
                                            key={revokeForm.key('country')}
                                            {...addressForm.getInputProps('country', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Table.Td>
                        </Table.Tr>
                        }

                        {props?.scopes.address && profile?.address?.value.city && <Table.Tr>
                            <Table.Td>
                                <Stack pl={15}>
                                    <Text>City</Text>
                                </Stack>
                            </Table.Td>
                            {profile && <Table.Td><Text>{profile.address?.value.city}</Text></Table.Td>}
                            <Table.Td>
                                {
                                    props.scopes.address.optional ? (
                                        <Checkbox
                                            key={revokeForm.key('city')}
                                            {...addressForm.getInputProps('city', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Table.Td>
                        </Table.Tr>
                        }


                        {props?.scopes.address && profile?.address?.value.street && <Table.Tr>
                            <Table.Td>
                                <Stack pl={15}>
                                    <Text>Street name</Text>
                                </Stack>
                            </Table.Td>
                            {profile && <Table.Td><Text>{profile.address?.value.street}</Text></Table.Td>}
                            <Table.Td>
                                {
                                    props.scopes.address.optional ? (
                                        <Checkbox
                                            key={revokeForm.key('street')}
                                            {...addressForm.getInputProps('street', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Table.Td>
                        </Table.Tr>
                        }

                        {props?.scopes.address && profile?.address?.value.street_number && <Table.Tr>
                            <Table.Td>
                                <Stack pl={15}>
                                    <Text>Street number</Text>
                                </Stack>
                            </Table.Td>
                            {profile && <Table.Td><Text>{profile.address?.value.street_number}</Text></Table.Td>}
                            <Table.Td>
                                {
                                    props.scopes.address.optional ? (
                                        <Checkbox
                                            key={revokeForm.key('street_number')}
                                            {...addressForm.getInputProps('street_number', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Table.Td>
                        </Table.Tr>
                        }
                    </Table.Tbody>
                </Table>
                <Group pt={48} justify="flex-end" align="center">
                    <Button onClick={() => openRevokeConsentModal()} variant="outline" color="red">Purge all</Button>
                    <Button type="submit">Revoke selected</Button>
                </Group>
            </form>
        </>
    )
}

function submitAddress(values: { country: boolean; city: boolean; street: boolean; street_number: boolean; }) {
    throw new Error("Function not implemented.");
}
