import { Group, Flex, Button, Spoiler, SimpleGrid, Stack, Text, Title } from "@mantine/core";
import { IconCircleNumber1Filled, IconCirclePlusFilled } from "@tabler/icons-react";
import { GiCardRandom } from "react-icons/gi";
import { ProfilePreview } from "@/app/components/profiles/ProfilePreview";
import { ApiProfile } from "@/app/components/profiles/types";

export function ChooseProfile(props: {
    randomBtnClick: () => void,
    profiles: ApiProfile[],
    onProfileSelect: (index: number) => void
    selected: number | undefined,
    newBtnClick: () => void,
    editBtnClick: (profileId: string) => void,
    required: string[]
}) {
    return (
        <>
            <Group justify='space-between' align="center">
                <Group gap={2}>
                    <IconCircleNumber1Filled color="gray" />
                    <Text size="lg">Choose a profile</Text>
                </Group>

                <Flex justify="flex-end">
                    <Group gap={'xs'} >
                        <Button aria-label="Create new profile"
                            leftSection={<IconCirclePlusFilled size={20} />}
                            autoContrast
                            onClick={props.newBtnClick}
                        >Create new</Button>
                        {/* <Button
                            aria-label="Create random profile"
                            leftSection={<GiCardRandom size={20} />}
                            autoContrast
                            variant="light"
                            onClick={props.randomBtnClick}
                        >Create random</Button> */}
                    </Group>
                </Flex>
            </Group>
            {props.profiles.length == 0 ? (

                <Stack justify="center" align="center">
                    <Title order={5} c="dimmed">No profiles yet </Title>
                    <Text c="dimmed">Create new one or random... </Text>
                </Stack>
            ) : (

                <Spoiler maxHeight={265} showLabel="Show more" hideLabel="Hide">
                    <SimpleGrid cols={{ base: 1, xs: 1, sm: 2, lg: 2, xl: 3 }}>
                        {props.profiles && props.profiles.map((profile, index) => (
                            <ProfilePreview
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
