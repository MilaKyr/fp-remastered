'use client';

import React, { useCallback } from "react";
import {
    Stack, Space, Container,
    Group, Button, Divider,
    Alert
} from "@mantine/core";
import { usePathname, useRouter, useSearchParams, notFound } from "next/navigation";
import { UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { getClient, getMyProfiles, Client, newConsent, getOauthRedirect, cancelConsent, logout } from "@/app/(auth)/utils";
import { decryptProfiles, encryptConsent } from "@/app/actions/crypto";
import { ApiProfile } from "@/app/components/profiles/types";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { useDisclosure, useForceUpdate, useViewportSize } from "@mantine/hooks";
import { ConsentHeader } from "@/app/components/consent/Header";
import { ChooseProfile } from "@/app/components/consent/ChooseProfile";
import { DataSelection } from "@/app/components/consent/SelectData";
import { BluredModal } from "@/app/components/BluredModal";
import { ProfileForm } from "@/app/components/profiles/ProfileForm";
import { notifications } from "@mantine/notifications";
import { IconInfoCircle } from "@tabler/icons-react";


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

    const [claimsExist, setClaimsExist] = React.useState(false);
    const [newSeen, { open: openNew, close: closeNew }] = useDisclosure();
    const [editSeen, { open: openEdit, close: closeEdit }] = useDisclosure();

    const [client, setClient] = React.useState<Client>();
    const [isLoading, setLoading] = React.useState(true);
    const [submitLoading, setSubmitLoading] = React.useState(false);

    const [selectedClaims, setSelectedClaims] = React.useState<Set<string>>(new Set());

    async function initProfiles(id?: string): Promise<{ index: number, profile: ApiProfile } | undefined> {
        try {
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
        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.push(`/login?callbackUrl=${pathname}&${searchParams.toString()}`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        }

    }
    async function init() {
        const clientId = searchParams.get("client_id");
        let scope = searchParams.get("scope");
        const idScope = searchParams.get("id_scope");
        if (clientId && scope) {
            try {
                if (idScope) {
                    scope += " " + idScope;
                }
                const client = await getClient(clientId, scope);
                required.current = new Set(Object.entries(client.scopes)
                    .filter((param) => !param[1].optional)
                    .map((param) => param[0]));
                console.log("client.scopes", client.scopes);
                setClaimsExist(Object.entries(client.scopes).length > 0);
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
        const data: { redirect_uri: string } = await cancelConsent(searchParams.toString());
        router.push(data.redirect_uri);
    }

    function cleanSearchParams(searchParams: string): string {
        const params = new URLSearchParams(searchParams)
        params.delete("prompt");
        return params.toString()
    }

    const createQueryString = useCallback(() => cleanSearchParams(searchParams.toString()), [searchParams])

    const submitConsent = async () => {
        if (client && selectedProfile) {
            setSubmitLoading(true);
            const toSend = await encryptConsent(client.rp.id, client.rp.key,
                selectedProfile, client.scopes, selectedClaims);
            const success = await newConsent(toSend);
            if (success === "success") {
                await getRedirect();
            } else {
                setSubmitLoading(false);
            }
        }
    }

    async function getRedirect() {
        const data = `${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/redirect?${createQueryString()}`;
        const link = document.createElement("a");
        link.href = data;
        link.click();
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
        try {
            const result = await initProfiles(id);
            if (result) {
                setProfileIndex(result.index);
                setSelectedProfile(result.profile);
                closeEdit();
            }
        } catch (err) {

            notifications.show({
                title: "Something went wrong!",
                message: "Try again in a few minutes...",
                color: "red"
            })

        }


    }

    if (isLoading) return <LoadingOverlay />

    return (
        <>
            <BluredModal
                opened={newSeen}
                onClose={closeNew}
                children={<ProfileForm submitLabel="Create and Select" required={required.current}
                    onSelect={SelectNew} />}
                title="New profile"
            />
            <BluredModal
                opened={editSeen}
                onClose={closeEdit}
                children={<ProfileForm
                    submitLabel="Save and Select"
                    id={selectedToEdit!}
                    required={required.current}
                    onSelect={SelectEdited} />}
                title="Edit profile"
            />
            <Container size={containerSize}>
                <Stack style={{ margin: 20 }}>
                    <ConsentHeader clientLogo={client!.rp.logo} clientName={client!.rp.name} />
                    <ChooseProfile
                        onProfileSelect={(index) => {
                            setProfileIndex(index);
                            if (profileData) {
                                setSelectedProfile(profileData[index]);
                                setSelectedClaims(new Set());
                            }

                        }}
                        selected={selectedIndex}
                        newBtnClick={openNew}
                        editBtnClick={(profileId) => { openEdit(); setSelectedToEdit(profileId) }}
                        profiles={profileData || []}
                        required={[...required.current]}
                    />

                    <Space h="md" />
                    {claimsExist ? (
                        <DataSelection
                            client={client!}
                            setSelectedClaims={setSelectedClaims}
                            selectedProfile={selectedProfile}
                            selectedClaims={selectedClaims}
                        />
                    ) : (
                        <Alert
                            title={`${client?.rp.name} didn't request any additional data`}
                            icon={<IconInfoCircle aria-label="information icon" />}>
                            Only obscured profile ID will be shared with the company.
                        </Alert>
                    )}
                    <Divider />

                    <Group justify="center" pt={25}>
                        <Button variant="outline" color="gray" onClick={cancel}>Cancel</Button>
                        <Button loading={submitLoading} disabled={!selectedProfile} onClick={submitConsent}>I agree</Button>
                    </Group>
                </Stack>
            </Container>
        </>
    )
}
