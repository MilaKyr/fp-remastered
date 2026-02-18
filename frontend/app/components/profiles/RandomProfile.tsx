import React from "react"
import { RandomProfile as RandomProfileType, randomUser } from "@/app/components/profiles/random";
import { ActionIcon, Avatar, Button, Card, Group, Pill, Stack, Text } from "@mantine/core";
import { IconAt, IconBriefcaseFilled, IconBuildings, IconCake, IconGenderFemale, IconGenderMale, IconMail, IconMap2, IconPhone, IconRefresh, IconUser } from "@tabler/icons-react";
import dayjs from "dayjs";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { encryptRandomProfile } from "@/app/actions/crypto";
import { createNewProfile } from "@/app/(auth)/utils";
import { faker } from '@faker-js/faker';

export const RandomProfile = (props: { fields?: string[], onSelect: (id: string) => void }) => {

    const fields = props.fields || ["login", "title", "name",
        "surname", "gender", "picture", "phone", "email",
        "dob", "location", "occupation", "company"];
    const [user, setUser] = React.useState<RandomProfileType>();
    const [isLoading, setLoading] = React.useState(true);

    const getRandomProfile = async () => {
        setLoading(true);
        const user = await randomUser(fields);
        if (user) {
            if (fields.includes("occupation")) {
                user.occupation = faker.person.jobTitle();
            }
            if (fields.includes("company")) {
                user.company = faker.company.name();
            }
            setUser(user);
            setLoading(false);
        }

    }
    React.useEffect(() => {
        getRandomProfile();
    }, [])

    const addProfile = async () => {
        if (user) {
            const newProfile = await encryptRandomProfile(user);
            if (newProfile) {
                let id = await createNewProfile(newProfile);
                props.onSelect(id);
            }

        }
    }
    if (isLoading) return <LoadingOverlay />
    return (
        <>
            <Card shadow="sm" radius="md" withBorder>

                <Card.Section >
                    <Group m={5} align="flex-start" justify="flex-start" >
                        <Stack>
                            <Avatar
                                mt={5}
                                ml={5}
                                w={64}
                                h={64}
                                name={user?.name?.first}
                                src={user?.picture?.thumbnail.startsWith("http") ? user?.picture?.thumbnail : `data:image/jpeg;base64,${user?.picture?.thumbnail}`}
                                alt="Profile image"
                            />
                        </Stack>

                        <Stack gap={1} pt={5}>
                            {(user?.name?.title || user?.name?.first || user?.name?.last) && <Group gap={6}><IconUser color="gray" size={16} /><Text>{user?.name?.title} {user?.name?.first} {user?.name?.last}</Text></Group>}
                            {user?.gender && <Group gap={6}>{user.gender == "Male" ? <IconGenderMale color="gray" size={16} /> : <IconGenderFemale color="gray" size={16} />}<Text>{user.gender}</Text></Group>}
                            {user?.phone && <Group gap={6}><IconPhone color="gray" size={16} /><Text>{user.phone}</Text></Group>}
                            {user?.login && <Group gap={6}><IconAt color="gray" size={16} /><Text>{user?.login?.username}</Text></Group>}
                            {user?.email && <Group gap={6}><IconMail color="gray" size={16} /><Text>{user?.email}</Text></Group>}
                            {user?.dob && <Group gap={6}><IconCake color="gray" size={16} /><Text>{dayjs(user?.dob.date).format('DD.MM.YYYY')}</Text></Group>}
                            {user?.occupation && <Group gap={6}><IconBriefcaseFilled color="gray" size={16} /><Text>{user?.occupation}</Text></Group>}
                            {user?.company && <Group gap={6}><IconBuildings color="gray" size={16} /><Text>{user?.company}</Text></Group>}
                            {user?.location && <Group gap={6}>

                                <Stack gap={0}>
                                    <Group gap={6}>
                                        <IconMap2 color="gray" size={16} />
                                        <Text style={{ textWrap: "wrap" }}>{user?.location.country}, {user?.location.city}</Text>
                                    </Group>
                                    <Text pl={22} style={{ textWrap: "wrap" }}>{user?.location.street.name},  {user?.location.street.number}</Text>
                                </Stack>

                            </Group>}

                        </Stack>
                    </Group>
                </Card.Section>

                <Group justify="flex-end" align="flex-end" >
                    <Pill size="lg">#Random</Pill>
                </Group>
                <Stack mt={20}>
                    <Group justify="space-between">
                        <ActionIcon onClick={getRandomProfile} size="lg" variant="outline"><IconRefresh /></ActionIcon>
                        <Button variant="filled" onClick={addProfile}>Select</Button>
                    </Group>

                </Stack>



            </Card>
        </>
    )
}