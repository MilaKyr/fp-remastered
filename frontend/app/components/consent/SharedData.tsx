import { Stack, Table, Text, Checkbox, Avatar, Tooltip, Title, Group, Button, useComputedColorScheme, Grid, Divider } from "@mantine/core";
import { ClientClaims, getSharedClaims, revokeConsent, updateConsent } from "@/app/(auth)/utils";
import { SharedProfileAPI } from "@/app/components/consent/types";
import React from "react";
import { useForm } from "@mantine/form";
import { base64Image } from "@/app/components/utils";
import { decryptSharedProfile } from "@/app/actions/crypto";
import { nprogress } from "@mantine/nprogress";
import { modals } from "@mantine/modals";

/**
 * 
 * @param id consent ID 
 * @param scopes RP's scopes
 * @param onRevokeAll function when all claims shoud be revoked
 * @returns 
 */
export const SharedClaims = (props: {
    id: string,
    scopes: ClientClaims,
    onRevokeAll: () => Promise<void>,
}) => {
    // currentl color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // appropariate gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";
    // shared profile data
    const [profile, setProfile] = React.useState<SharedProfileAPI | undefined>();

    // revoke form handles all the scopes that can be revokes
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

    // address form for detailed address components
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

    // intiialtes the components by fetching shared claims and decrypting them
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

    // Modal is shown when user chooses to revoke all claims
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
                    await props.onRevokeAll();
                }
                nprogress.complete();
            },
        });

    // revokes selected claims
    const revokeSelected = async () => {
        // preprate list of address parameters to revoke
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
        // if profile exist, fill the revokedScopes array with IDs of the selected claims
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
                <Text size="sm" c={dimmed}>Choose what to revoke or purge all.</Text>
            </Stack>
            <Stack hiddenFrom="sm">

                <Grid justify="flex-start" align="center">
                    {profile?.photo && (
                        <>
                            <Grid.Col span={12}><Stack gap={1}>
                                <Text>Photo</Text>
                                <Text size="sm" c={dimmed}>{props.scopes.photo.purpose}</Text>
                            </Stack>
                            </Grid.Col>

                            <Grid.Col span={1}>{
                                props.scopes.photo.optional ? (
                                    <Checkbox
                                        id="Select photo xs"
                                        aria-label="Select photo xs"
                                        key={revokeForm.key('photo')}
                                        {...revokeForm.getInputProps('photo', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                            id="Disabled photo xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}>{profile && <Avatar alt="Avatar" src={base64Image(profile?.photo?.value)} />}</Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>

                        </>)}


                    {profile?.title && (
                        <>
                            <Grid.Col span={12}><Stack gap={1}>
                                <Text>Title</Text>
                                <Text size="sm" c={dimmed}>{props.scopes.title.purpose}</Text>
                            </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>{
                                props.scopes.title.optional ? (
                                    <Checkbox
                                        id="Select title xs"
                                        aria-label="Select title xs"
                                        key={revokeForm.key('title')}
                                        {...revokeForm.getInputProps('title', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                            id="Disabled title xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}>{profile && <Text>{profile.title.value}</Text>}</Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>)}



                    {profile?.gender && (
                        <>
                            <Grid.Col span={12}><Stack gap={1}>
                                <Text>Gender</Text>
                                <Text size="sm" c={dimmed}>{props.scopes.gender.purpose}</Text>
                            </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>{
                                props.scopes.gender.optional ? (
                                    <Checkbox
                                        id="Select gender xs"
                                        aria-label="Select gender xs"
                                        key={revokeForm.key('gender')}
                                        {...revokeForm.getInputProps('gender', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                            id="Disabled gender xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}>{profile && <Text>{profile.gender.value}</Text>}</Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>


                        </>)}

                    {profile?.name && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Name</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.name.purpose}</Text>
                                </Stack></Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.name.optional ? (
                                        <Checkbox
                                            id="Select name xs"
                                            aria-label="Select name xs"
                                            key={revokeForm.key('name')}
                                            {...revokeForm.getInputProps('name', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled name xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}>{profile && <Text>{profile.name.value}</Text>}</Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}

                    {profile?.surname && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Surname</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.surname.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.surname.optional ? (
                                        <Checkbox
                                            id="Select surname xs"
                                            aria-label="Select surname xs"
                                            key={revokeForm.key('surname')}
                                            {...revokeForm.getInputProps('surname', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled surname xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}>
                                <Text>{profile.surname.value}</Text>
                            </Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}

                    {profile?.date_of_birth && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Date of birth</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.date_of_birth.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.date_of_birth.optional ? (
                                        <Checkbox
                                            id="Select date of birth xs"
                                            aria-label="Select date of birth xs"
                                            key={revokeForm.key('date_of_birth')}
                                            {...revokeForm.getInputProps('date_of_birth', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled date of birth xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}><Text>{profile.date_of_birth.value}</Text></Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}

                    {profile?.username && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Username</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.username.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.username.optional ? (
                                        <Checkbox
                                            id="Select username xs"
                                            aria-label="Select username xs"
                                            key={revokeForm.key('username')}
                                            {...revokeForm.getInputProps('username', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled username xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}><Text>{profile.username.value}</Text></Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}

                    {profile?.email && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Email</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.email.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.email.optional ? (
                                        <Checkbox
                                            id="Select email xs"
                                            aria-label="Select email xs"
                                            key={revokeForm.key('email')}
                                            {...revokeForm.getInputProps('email', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled email xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}><Text>{profile.email.value}</Text></Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}

                    {profile?.occupation && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Occupation</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.occupation.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.occupation.optional ? (
                                        <Checkbox
                                            id="Select occupation xs"
                                            aria-label="Select occupation xs"
                                            key={revokeForm.key('occupation')}
                                            {...revokeForm.getInputProps('occupation', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled occupation xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}><Text>{profile.occupation.value}</Text></Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}
                    {profile?.company && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Company</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.company.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.company.optional ? (
                                        <Checkbox
                                            id="Select company xs"
                                            aria-label="Select company xs"
                                            key={revokeForm.key('company')}
                                            {...revokeForm.getInputProps('company', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled company xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}><Text>{profile.company.value}</Text></Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}

                    {profile?.phone && (
                        <>
                            <Grid.Col span={12}>
                                <Stack gap={1}>
                                    <Text>Phone</Text>
                                    <Text size="sm" c={dimmed}>{props.scopes.phone.purpose}</Text>
                                </Stack>
                            </Grid.Col>
                            <Grid.Col span={1}>
                                {
                                    props.scopes.phone.optional ? (
                                        <Checkbox
                                            id="Select phone xs"
                                            aria-label="Select phone xs"
                                            key={revokeForm.key('phone')}
                                            {...revokeForm.getInputProps('phone', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled phone xs"
                                                aria-label="Disabled checkbox xs"
                                                indeterminate
                                                defaultChecked
                                                disabled
                                            >
                                            </Checkbox>
                                        </Tooltip>
                                    )
                                }
                            </Grid.Col>
                            <Grid.Col span={11}><Text>{profile.phone.value}</Text></Grid.Col>
                            <Grid.Col span={12}> <Divider /></Grid.Col>
                        </>
                    )}


                    {props?.scopes.address && profile?.address && (
                        <Grid.Col span={12}>
                            <Stack gap={1}>
                                <Text>Address</Text>
                                <Text size="sm" c={dimmed}>{props.scopes.address.purpose}</Text>
                            </Stack>
                        </Grid.Col>
                    )}

                    {props?.scopes.address && profile?.address?.value.country && (
                        <>
                            <Grid.Col span={12}><Text c={dimmed} size="xs" fw={700}>Country</Text></Grid.Col>
                            <Grid.Col span={1}>{
                                props.scopes.address.optional ? (
                                    <Checkbox
                                        id="Select country xs"
                                        aria-label="Select country xs"
                                        key={revokeForm.key('country')}
                                        {...addressForm.getInputProps('country', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                            id="Disabled country xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}><Text>{profile.address?.value.country}</Text></Grid.Col>

                        </>
                    )}

                    {props?.scopes.address && profile?.address?.value.city && (
                        <>
                            <Grid.Col span={12}><Text c={dimmed} size="xs" fw={700}>City</Text></Grid.Col>
                            <Grid.Col span={1}>{
                                props.scopes.address.optional ? (
                                    <Checkbox
                                        id="Select city xs"
                                        aria-label="Select city xs"
                                        key={revokeForm.key('city')}
                                        {...addressForm.getInputProps('city', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                            id="Disabled city xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}><Text>{profile.address?.value.city}</Text></Grid.Col>
                        </>
                    )}


                    {props?.scopes.address && profile?.address?.value.street && (
                        <>
                            <Grid.Col span={12}><Text c={dimmed} size="xs" fw={700}>Street name</Text></Grid.Col>
                            <Grid.Col span={1}>{
                                props.scopes.address.optional ? (
                                    <Checkbox
                                        id="Select address street xs"
                                        aria-label="Select address street xs"
                                        key={revokeForm.key('street')}
                                        {...addressForm.getInputProps('street', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                            id="Disabled address street  xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}><Text>{profile.address?.value.street}</Text></Grid.Col>

                        </>
                    )}

                    {props?.scopes.address && profile?.address?.value.street_number && (
                        <>
                            <Grid.Col span={12}><Text c={dimmed} size="xs" fw={700}>Street number</Text></Grid.Col>
                            <Grid.Col span={1}>{
                                props.scopes.address.optional ? (
                                    <Checkbox
                                        id="Select address number xs"
                                        aria-label="Select street number xs"
                                        key={revokeForm.key('street_number')}
                                        {...addressForm.getInputProps('street_number', { type: "checkbox" })}
                                    >
                                    </Checkbox>
                                ) : (
                                    <Tooltip label="This information is mandatory and can only be purged">
                                        <Checkbox
                                             id="Disabled address number xs"
                                            aria-label="Disabled checkbox xs"
                                            indeterminate
                                            defaultChecked
                                            disabled
                                        >
                                        </Checkbox>
                                    </Tooltip>
                                )
                            }</Grid.Col>
                            <Grid.Col span={11}><Text>{profile.address?.value.street_number}</Text></Grid.Col>
                        </>)}
                </Grid>

            </Stack>

            <form onSubmit={revokeForm.onSubmit(revokeSelected)}>

                <Table highlightOnHover withRowBorders={false} visibleFrom="sm">
                    <Table.Thead>
                        <Table.Tr >
                            <Table.Th aria-label="Scope name" style={{ color: dimmed, fontSize: 10, fontWeight: 100 }}>Scope</Table.Th>
                            <Table.Th aria-label="Scope value" style={{ color: dimmed, fontSize: 10, fontWeight: 100 }}>Data your shared</Table.Th>
                            <Table.Th aria-label="Checkboxes" style={{ color: dimmed, fontSize: 10, fontWeight: 100 }}>Check if should be revoked</Table.Th>
                        </Table.Tr>
                    </Table.Thead>
                    <Table.Tbody>
                        {profile?.photo && (
                            <Table.Tr >
                                <Table.Td>
                                    <Stack gap={1}>
                                        <Text>Photo</Text>
                                        <Text size="sm" c={dimmed}>{props.scopes.photo.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Avatar alt="Avatar" src={base64Image(profile?.photo?.value)} /></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.photo.optional ? (
                                            <Checkbox
                                                id='Select photo'
                                                aria-label="Select photo"
                                                key={revokeForm.key('photo')}
                                                {...revokeForm.getInputProps('photo', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled photo'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.title.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.title.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.title.optional ? (
                                            <Checkbox
                                                id='Select title'
                                                aria-label="Select title"
                                                key={revokeForm.key('title')}
                                                {...revokeForm.getInputProps('title', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled title'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.gender.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.gender.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.gender.optional ? (
                                            <Checkbox
                                                id='Select gender'
                                                aria-label="Select gender"
                                                key={revokeForm.key('gender')}
                                                {...revokeForm.getInputProps('gender', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id="Disabled gender"
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.name.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.name.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.name.optional ? (
                                            <Checkbox
                                                id='Select name'
                                                aria-label="Select name"
                                                key={revokeForm.key('name')}
                                                {...revokeForm.getInputProps('name', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled name'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.surname.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.surname.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.surname.optional ? (
                                            <Checkbox
                                                id='Select surname'
                                                aria-label="Select surname"
                                                key={revokeForm.key('surname')}
                                                {...revokeForm.getInputProps('surname', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled surname'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.date_of_birth.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.date_of_birth.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.date_of_birth.optional ? (
                                            <Checkbox
                                                id='Select date of birth'
                                                aria-label="Select date of birth"
                                                key={revokeForm.key('date_of_birth')}
                                                {...revokeForm.getInputProps('date_of_birth', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled date of birth'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.username.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.username.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.username.optional ? (
                                            <Checkbox
                                                id='Select username'
                                                aria-label="Select username"
                                                key={revokeForm.key('username')}
                                                {...revokeForm.getInputProps('username', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled username'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.email.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.email.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.email.optional ? (
                                            <Checkbox
                                                id='Select email'
                                                aria-label="Select email"
                                                key={revokeForm.key('email')}
                                                {...revokeForm.getInputProps('email', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled email'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.occupation.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.occupation.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.occupation.optional ? (
                                            <Checkbox
                                                id='Select occupation'
                                                aria-label="Select occupation"
                                                key={revokeForm.key('occupation')}
                                                {...revokeForm.getInputProps('occupation', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id='Disabled occupation'
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.company.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.company.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.company.optional ? (
                                            <Checkbox
                                                id="Select company"
                                                aria-label="Select company"
                                                key={revokeForm.key('company')}
                                                {...revokeForm.getInputProps('company', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id="Disabled company"
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.phone.purpose}</Text>
                                    </Stack>
                                </Table.Td>
                                {profile && <Table.Td><Text>{profile.phone.value}</Text></Table.Td>}
                                <Table.Td>
                                    {
                                        props.scopes.phone.optional ? (
                                            <Checkbox
                                                id="Select phone"
                                                aria-label="Select phone"
                                                key={revokeForm.key('phone')}
                                                {...revokeForm.getInputProps('phone', { type: "checkbox" })}
                                            >
                                            </Checkbox>
                                        ) : (
                                            <Tooltip label="This information is mandatory and can only be purged">
                                                <Checkbox
                                                    id="Disabled phone"
                                                    aria-label="Disabled checkbox"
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
                                        <Text size="sm" c={dimmed}>{props.scopes.address.purpose}</Text>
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
                                            id="Select country"
                                            aria-label="Select country"
                                            key={revokeForm.key('country')}
                                            {...addressForm.getInputProps('country', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled country"
                                                aria-label="Disabled checkbox"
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
                                            id="Select city"
                                            aria-label="Select city"
                                            key={revokeForm.key('city')}
                                            {...addressForm.getInputProps('city', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled city"
                                                aria-label="Disabled checkbox"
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
                                            id="Select address street"
                                            aria-label="Select address street"
                                            key={revokeForm.key('street')}
                                            {...addressForm.getInputProps('street', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                id="Disabled address street"
                                                aria-label="Disabled checkbox"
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
                                            id="Select address number"
                                            aria-label="Select street number"
                                            key={revokeForm.key('street_number')}
                                            {...addressForm.getInputProps('street_number', { type: "checkbox" })}
                                        >
                                        </Checkbox>
                                    ) : (
                                        <Tooltip label="This information is mandatory and can only be purged">
                                            <Checkbox
                                                 id="Disabled address number"
                                                aria-label="Disabled checkbox"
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
