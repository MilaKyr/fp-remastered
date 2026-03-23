import { Avatar, Button, Card, Divider, Group, Pill, Stack, Text, Tooltip, useComputedColorScheme } from "@mantine/core";
import {
    IconAt, IconBriefcaseFilled, IconBuildings, IconCake, IconGenderFemale,
    IconGenderGenderqueer, IconGenderMale,
    IconInfoTriangle,
    IconMail, IconMap2, IconPhone, IconUser
} from "@tabler/icons-react";
import dayjs from "dayjs";
import React from "react";
import { SharedCompany } from "@/app/components/profiles/types";
import { base64Image } from "@/app/components/utils";
import Link from "next/link";

interface Props {
    id: string;
    name?: string;
    photo?: string;
    title?: string;
    surname?: string;
    phone?: string;
    username?: string;
    email?: string;
    occupation?: string;
    company?: string;
    dateOfBirth?: string | undefined;
    gender?: string;
    address?: {
        country?: string;
        city?: string;
        street?: string;
        number?: string;
    }
    category: string;
    buttons: React.ReactElement,
    required?: string[],
    full?: boolean,
    sharedWith?: SharedCompany[],
    editBtn?: () => void
}


/**
 * Component that renders the profile
 * @param props
 * @returns 
 */
export const ProfilePreview = (props: Props) => {
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    /**Profile avatar */
    const ProfileAvatar = () => (
        <Avatar
            key={props.username}
            name={props.username}
            color="initials"
            mt={5}
            ml={5}
            size={"xl"}
            src={props.photo && base64Image(props.photo)}
            alt="Avatar"
        ></Avatar>
    )

    // Profile name
    const ProfileName = () => {
        let name = "";
        if (props.title) {
            name += props.title;
        }
        if (props.name) {
            if (name.length > 0) {
                name += " ";
            }
            name += props.name;
        }
        if (props.surname) {
            if (name.length > 0) {
                name += " ";
            }
            name += props.surname;
        }
        if (name.length > 0) {
            return (<Group gap={6}><IconUser color="gray" size={16} aria-label="Icon user" /><Text>{name}</Text></Group>)
        }
        return null
    }

    // Profile address combined into string
    const Address = () => {
        if (!props?.address) {
            return null;
        }
        let countryAndCity = "";
        if (props.address.country) {
            countryAndCity += props.address.country;
        }
        if (props.address.city) {
            if (countryAndCity.length > 0) {
                countryAndCity += " ";
            }
            countryAndCity += props.address.city;
        }

        let street = "";
        if (props.address.street) {
            street += props.address.street;
        }
        if (props.address.number) {
            if (street.length > 0) {
                street += " ";
            }
            street += props.address.number;
        }

        return (
            <Group gap={6}>
                <Stack gap={0}>
                    {countryAndCity.length > 0 && (
                        <Group gap={6}>
                            <IconMap2 color="gray" size={16} aria-label="Icon map" />
                            <Text style={{ textWrap: "wrap" }}>{countryAndCity}</Text>
                        </Group>
                    )}
                    {street.length > 0 ? (
                        <Text pl={22} style={{ textWrap: "wrap" }}>{street}</Text>
                    ) : (
                        <Group gap={6}>
                            <IconMap2 color="gray" size={16} aria-label="Icon map" />
                            <Text pl={22} style={{ textWrap: "wrap" }}>{street}</Text>
                        </Group>
                    )}
                </Stack>
            </Group>
        )
    }

    // profile gender and appropriate icon
    const ProfileGender = () => {
        if (!props.gender) {
            return null;
        }
        let icon;
        if (props.gender.toLocaleLowerCase() === "male") {
            icon = <IconGenderMale color="gray" size={16} aria-label="Icon gender male" />;
        } else if ((props.gender.toLocaleLowerCase() === "female")) {
            icon = <IconGenderFemale color="gray" size={16} aria-label="Icon gender female" />;
        } else {
            icon = <IconGenderGenderqueer color="gray" size={16} aria-label="Icon gender queer" />;
        }
        return <Group gap={6}>{icon}<Text>{props.gender}</Text></Group>
    }

    return (
        <Card shadow="sm" radius="md" withBorder key={props.id}>
            <Card.Section >
                <Group m={5} align="flex-start" justify={props.full ? "flex-start" : "space-between"} >
                    <Group align="flex-start" justify="flex-start">
                        <Stack><ProfileAvatar /></Stack>

                        <Stack gap={1} pt={5}>
                            <ProfileName />
                            {props?.phone && <Group gap={6}><IconPhone color="gray" size={16} aria-label="Icon phone" /><Text>{props.phone}</Text></Group>}
                            {props?.username && <Group gap={6}><IconAt color="gray" size={16} aria-label="Icon username" /><Text>{props?.username}</Text></Group>}
                            {props?.email && <Group gap={6}><IconMail color="gray" size={16} aria-label="Icon email" /><Text>{props?.email}</Text></Group>}
                            {props?.dateOfBirth && <Group gap={6}><IconCake color="gray" size={16} aria-label="Icon date of birth" /><Text>{dayjs(props.dateOfBirth).format('DD.MM.YYYY')}</Text></Group>}
                            {props?.occupation && <Group gap={6}><IconBriefcaseFilled color="gray" size={16} aria-label="Icon occupation" /><Text>{props?.occupation}</Text></Group>}
                            {props?.company && <Group gap={6}><IconBuildings color="gray" size={16} aria-label="Icon company" /><Text>{props?.company}</Text></Group>}
                            <Address />
                            <ProfileGender />
                        </Stack>
                    </Group>
                    {!props.full &&
                        <Group justify="flex-end" pt={5} m={5}>
                            <Tooltip label="This profile misses required information">
                                <IconInfoTriangle color="yellow" size={18} aria-label="Icon importan info" />
                            </Tooltip>
                        </Group>}


                </Group>

            </Card.Section>

            <Group justify="flex-end" align="flex-end" >
                <Pill size="lg">#{props.category}</Pill>
            </Group>
            <Card.Section h={"20%"} pl={20} pr={20} pt={20} mb={20} style={{ marginTop: 'auto' }}>
                <Stack gap={6} justify="flex-start">
                    <Divider my={5} />
                    <Text size="xs" c={computedColorScheme === "dark" ? "#adb5bd" : "#495057"}>{props.sharedWith && props.sharedWith?.length > 0 ? "Shared with: " : "You don't share this profile yet"}</Text>
                    <Tooltip.Group openDelay={300} closeDelay={100}>
                        <Avatar.Group spacing="sm">
                            {props.sharedWith && props.sharedWith.map((rp) => (
                                <Link key={rp.name} href={"/dashboard/consents"}>
                                    <Tooltip key={rp.name} label={rp.name} withArrow>
                                        <Avatar alt={`${rp.name} logo`} bga={"white"} src={`${rp.logo}`} radius="xl" />
                                    </Tooltip>
                                </Link>
                            ))}
                        </Avatar.Group>
                    </Tooltip.Group>

                </Stack>
            </Card.Section>
            <Stack style={{ marginTop: 'auto' }}>
                <Group align="flex-end" justify={props.full ? "flex-end" : "space-between"}>
                    {!props.full && <Button onClick={props.editBtn} >Edit</Button>}
                    {props.buttons}
                </Group>

            </Stack>

        </Card>
    )
}