'use client';

import { Group, Button, Spoiler, SimpleGrid, Stack, Text, Title, useComputedColorScheme } from "@mantine/core";
import { IconCircleNumber1Filled, IconCirclePlusFilled } from "@tabler/icons-react";
import { ProfilePreview } from "@/app/components/profiles/ProfilePreview";
import { ApiProfile } from "@/app/components/profiles/types";

/**
 * Components that allows users to choose a profile
 * @param profiles list of available profiles to render
 * @param onProfileSelect function to run when rprofile is selected
 * @param selected id of the selected profile
 * @param newBtnClick function to call when button to add new profile is clicked
 * @param editBtnClick function to call when button to edit profile is clicked
 * @param required list of required claims
 */
export function ChooseProfile(props: {
    profiles: ApiProfile[],
    onProfileSelect: (index: number) => void
    selected: number | undefined,
    newBtnClick: () => void,
    editBtnClick: (profileId: string) => void,
    required: string[]
}) {
    // current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // propoer gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    return (
        <>
            <Group justify='space-between' align="center">
                <Group gap={2}>
                    <IconCircleNumber1Filled color="gray" aria-label="Step 1" />
                    <Text size="lg">Choose a profile</Text>
                </Group>
                <Button aria-label="Create new profile"
                    leftSection={<IconCirclePlusFilled size={20} aria-label="Plus icon" />}
                    autoContrast
                    onClick={props.newBtnClick}
                >Create new</Button>
            </Group>
            {props.profiles.length == 0 ? (

                <Stack justify="center" align="center">
                    <Title order={5} c={dimmed}>No profiles yet </Title>
                    <Text c={dimmed}>Create a new one... </Text>
                </Stack>
            ) : (

                <Spoiler id="spoiler" maxHeight={300} showLabel="Show more" hideLabel="Hide" aria-label="Spoiler" role="group"  >
                    <SimpleGrid cols={{ base: 1, xs: 1, sm: 2, lg: 2, xl: 3 }}>
                        {props.profiles && props.profiles.map((profile, index) => (
                            <ProfilePreview
                                aria-labelledby="spoiler"
                                key={index}
                                full={profile.full}
                                required={props.required}
                                id={profile.id}
                                username={profile.username?.value}
                                email={profile.email?.value}
                                title={profile.title?.value}
                                photo={profile.photo?.value}
                                phone={profile.phone?.value}
                                dateOfBirth={profile.date_of_birth?.value}
                                address={profile.address?.value}
                                gender={profile.gender?.value}
                                name={profile.name?.value}
                                surname={profile.surname?.value}
                                category={typeof (profile.category) === 'string' ? profile.category : profile.category.Other}
                                editBtn={() => props.editBtnClick(profile.id)}
                                buttons={
                                    <Stack mt={10} align="flex-end">
                                        <Button variant="outline"
                                            styles={{
                                                root: {
                                                    color: !profile.full ? '#666666' : index === props.selected ? "#40c057" : "#4dabf7",
                                                }
                                            }}
                                            disabled={index === props.selected || !profile.full}
                                            onClick={() => props.onProfileSelect(index)}>
                                            {index === props.selected ? "Selected" : "Select"}</Button>
                                    </Stack>
                                }
                            />
                        ))}
                    </SimpleGrid>
                </Spoiler>

            )}

        </>
    )
}
