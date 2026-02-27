'use client';

import React from "react";
import {
    Stack, Space, Container,
    Group, Button, Divider
} from "@mantine/core";
import { usePathname, useRouter, useSearchParams, notFound } from "next/navigation";
import {UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { getClient, getMyProfiles, Client, newConsent, getOauthRedirect, cancelConsent, logout } from "@/app/(auth)/utils";
import { decryptProfiles, encryptConsent } from "@/app/actions/crypto";
import { ApiProfile } from "@/app/components/profiles/types";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { useDisclosure, useForceUpdate, useViewportSize } from "@mantine/hooks";
import { RandomProfile } from "@/app/components/profiles/RandomProfile";
import { ConsentHeader } from "@/app/components/consent/Header";
import { ChooseProfile } from "@/app/components/consent/ChooseProfile";
import { DataSelection } from "@/app/components/consent/SelectData";
import { BluredModal } from "@/app/components/BluredModal";
import { ProfileForm } from "@/app/components/profiles/ProfileForm";
import { notifications } from "@mantine/notifications";


function isMissing(profile: ApiProfile, required: string[]) {
    let hasMissing = false;
    type Key = keyof typeof profile;
    const availableProps = new Set(Object.keys(profile));
    for (let i = 0; i < required.length; i++) {
        const req = required[i];
        if (!availableProps.has(req) || profile[req as Key] === undefined) {
            hasMissing = true;
        }
    }
    return hasMissing;
}


export default function OAuth() {
    const router = useRouter();
    const pathname = usePathname();
    const forceUpdate = useForceUpdate();
    const searchParams = useSearchParams();
    const { width } = useViewportSize();
    const containerSize = width < 600 ? '2xl' : 'xl';
    const [selectedProfile, setSelectedProfile] = React.useState<ApiProfile>();
    const [selectedToEdit, setSelectedToEdit] = React.useState<string | undefined>();
    const required = React.useRef<Set<string>>(new Set());
    const [selectedIndex, setProfileIndex] = React.useState<number | undefined>();
    const [profileData, setProfileData] = React.useState<ApiProfile[]>([]);

    const [randomSeen, { open: openRandom, close: closeRandom }] = useDisclosure();
    const [newSeen, { open: openNew, close: closeNew }] = useDisclosure();
    const [editSeen, { open: openEdit, close: closeEdit }] = useDisclosure();

    const [client, setClient] = React.useState<Client>();
    const [isLoading, setLoading] = React.useState(true);

    const [selectedClaims, setSelectedClaims] = React.useState<Set<string>>(new Set());

    async function initProfiles(id?: string): Promise<{ index: number, profile: ApiProfile } | undefined> {
        const profiles = await getMyProfiles();
        const decrypted = await decryptProfiles(profiles);
        if (decrypted) {
            let newProfiles = decrypted;
            newProfiles.forEach((profile) => {
                if (isMissing(profile, [...required.current])) {
                    profile.full = false;
                } else {
                    profile.full = true;
                }
            })
            newProfiles = newProfiles.sort((a, b) => a.full === b.full ? 0 : a.full ? -1 : 1);
            setProfileData(newProfiles || []);
            let retunedIndex = newProfiles.findIndex((profile) => profile.id == id);
            return { index: retunedIndex, profile: newProfiles[retunedIndex] };
        }
    }
    async function init() {
        const clientId = searchParams.get("client_id");
        const scope = searchParams.get("scope");
        if (clientId && scope) {
            try {
                const client = await getClient(clientId, scope);
                required.current = new Set(Object.entries(client.scopes)
                    .filter((param) => !param[1].optional)
                    .map((param) => param[0]));
                await initProfiles();
                setClient(client);
            } catch (error) {

                if (error instanceof UnauthorisedError) {
                    router.push(`/login?callbackUrl=${pathname}&${searchParams.toString()}`);
                } else if (error instanceof ResourceNotFoundError) {
                    router.replace("/notFound")
                } else if (error instanceof ServerError) {
                    router.replace("/Error")
                }
            } finally {
                setLoading(false);
            }
            return;
        }
        notFound();
    }

    React.useEffect(() => {
        const loginReq = searchParams.get("login_required");
        if ((loginReq && loginReq === "true")) {
            logout();
        }
        init();
    }, [])

    const cancel = async () => {
        const data: { redirect: string } = await cancelConsent(searchParams.toString());
        router.push(data.redirect);
    }


    const submitConsent = async () => {
        if (client && selectedProfile) {
            const toSend = await encryptConsent(client.rp.id, client.rp.key,
                selectedProfile, client.scopes, selectedClaims);
            let authCode = await newConsent(toSend);
            if (authCode) {
                await getRedirect();
            }

        }

    }

    async function getRedirect() {
        const data: { redirect_uri: string, data?: { code: string, iss: string, none?: string } } = await getOauthRedirect(searchParams.toString());
        router.push(data.redirect_uri);
    }

    const fieldToRequest = (): string[] => {
        let out: string[] = [];
        if (client) {
            const fields = Object.keys(client?.scopes);
            fields.forEach((field) => {
                if (field == "username") {
                    out.push("login");
                } else if (field == "date_of_birth") {
                    out.push("dob");
                } else if (field == "photo") {
                    out.push("picture");
                } else if (field == "address") {
                    out.push("location");
                } else {
                    out.push(field);
                }
            })
        }
        return out;
    }

    const selectRandom = async (id: string) => {
        const result = await initProfiles(id);
        if (result) {
            setProfileIndex(result.index);
            setSelectedProfile(result.profile);
            forceUpdate();
            closeRandom();
            return;
        }
        notifications.show({
            title: "Something went wrong!",
            message: "Try again in a few minutes...",
            color: "red"
        })
    }

    const SelectNew = async (id: string) => {
        const result = await initProfiles(id);
        if (result) {
            setProfileIndex(result.index);
            setSelectedProfile(result.profile);
            closeNew();
            forceUpdate();
            return;
        }
        notifications.show({
            title: "Something went wrong!",
            message: "Try again in a few minutes...",
            color: "red"
        })
    }

    const SelectEdited = async (id: string) => {
        const result = await initProfiles(id);
        if (result) {
            setProfileIndex(result.index);
            setSelectedProfile(result.profile);
            closeEdit();
            forceUpdate();
            return;
        }
        notifications.show({
            title: "Something went wrong!",
            message: "Try again in a few minutes...",
            color: "red"
        })
    }

    if (isLoading) return <LoadingOverlay />

    return (
        <>
            <BluredModal
                opened={randomSeen}
                onClose={closeRandom}
                children={<RandomProfile fields={fieldToRequest()} onSelect={selectRandom} />}
                title="Random profile"
            />
            <BluredModal
                opened={newSeen}
                onClose={closeNew}
                children={<ProfileForm required={required.current}
                    buttons={
                        <Group justify="flex-end" mt={10}>
                            <Button variant="filled" type={"submit"}>Create and Select</Button>
                        </Group>

                    }
                    onSelect={SelectNew} />}
                title="New profile"
            />
            <BluredModal
                opened={editSeen}
                onClose={closeEdit}
                children={<ProfileForm id={selectedToEdit!} required={required.current}
                    buttons={
                        <Group justify="flex-end" mt={10}>
                            <Button variant="filled" type={"submit"}>Save and Select</Button>
                        </Group>

                    }
                    onSelect={SelectEdited} />}
                title="Edit profile"
            />
            <Container size={containerSize}>
                <Stack style={{ margin: 20 }}>
                    <ConsentHeader clientLogo={client!.rp.name} clientName={client!.rp.name} />
                    <ChooseProfile
                        onProfileSelect={(index) => {
                            setProfileIndex(index);
                            if (profileData) {
                                setSelectedProfile(profileData[index]);
                                setSelectedClaims(new Set());
                            }

                        }}
                        selected={selectedIndex}
                        randomBtnClick={openRandom}
                        newBtnClick={openNew}
                        editBtnClick={(profileId) => { openEdit(); setSelectedToEdit(profileId) }}
                        profiles={profileData || []}
                        required={[...required.current]}
                    />

                    <Space h="md" />
                    {selectedProfile && <DataSelection
                        client={client!}
                        setSelectedClaims={setSelectedClaims}
                        selectedProfile={selectedProfile}
                        selectedClaims={selectedClaims}
                    />}
                    <Divider />

                    <Group justify="center" pt={25}>
                        <Button variant="outline" color="gray" onClick={cancel}>Cancel</Button>
                        <Button disabled={!selectedProfile} onClick={submitConsent}>I agree</Button>
                    </Group>
                </Stack>
            </Container>
        </>
    )
}
