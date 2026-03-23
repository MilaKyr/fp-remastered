'use client';

import React, { useCallback } from "react";
import {
    Stack, Space, Container,
    Group, Button, Divider,
    Alert
} from "@mantine/core";
import { usePathname, useRouter, useSearchParams, notFound } from "next/navigation";
import { UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { getClient, getMyProfiles, Client, newConsent, cancelConsent, logout } from "@/app/(auth)/utils";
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
import { cleanSearchParams, isMissing } from "./utils";

/**
 * Oauth page where users can grant or deny consent
 */
export default function OAuth() {
    // router used for redirection
    const router = useRouter();
    // path to use if user should be redirected to login first
    const pathname = usePathname();
    // update the page
    const forceUpdate = useForceUpdate();
    // query params in the URL
    const searchParams = useSearchParams();
    // screen width
    const { width } = useViewportSize();
    // container size to render
    const containerSize = width < 600 ? '2xl' : 'xl';
    // selected profile
    const [selectedProfile, setSelectedProfile] = React.useState<ApiProfile>();
    // indicator if the profile was selected to be edited
    const [selectedToEdit, setSelectedToEdit] = React.useState<string | undefined>();
    // set of claims that are required by the RP
    const required = React.useRef<Set<string>>(new Set());
    // index of the selected profile
    const [selectedIndex, setProfileIndex] = React.useState<number | undefined>();
    // profile information
    const [profileData, setProfileData] = React.useState<ApiProfile[]>([]);

    // indicator if claims exists or its just OpenID  request without any scope
    const [claimsExist, setClaimsExist] = React.useState(false);
    // indicator if modal with new profile should be visible
    const [newSeen, { open: openNew, close: closeNew }] = useDisclosure();
    // indicator if profile editor should be visible
    const [editSeen, { open: openEdit, close: closeEdit }] = useDisclosure();

    // RP information
    const [client, setClient] = React.useState<Client>();
    // idicator if resources has been loaded
    const [isLoading, setLoading] = React.useState(true);
    // submit button loading state indicator
    const [submitLoading, setSubmitLoading] = React.useState(false);
    // set of the selected claims to share by the user
    const [selectedClaims, setSelectedClaims] = React.useState<Set<string>>(new Set());

    /**
     * Initialise profiles
     * Gets the profile from backend and decrypts them
     * If the profile is missing some information, it add the full field in the profile to false
     * @param id: profile ID, optional
     * @returns index of the profile ID from the parameters and profile
     * */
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
                // sort profiles by selected that ones that has full set of data
                newProfiles = newProfiles.sort((a, b) => a.full === b.full ? 0 : a.full ? -1 : 1);
                setProfileData(newProfiles || []);
                let retunedIndex = newProfiles.findIndex((profile) => profile.id == id);
                return { index: retunedIndex, profile: newProfiles[retunedIndex] };
            }
            // if request did not succeed, redirect to another pages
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

    /**
     * Initialisation function
     * Requests to filter the scope associated with the RP
     * If the profile is missing some information, it add the full field in the profile to false
     * */
    async function init() {
        const clientId = searchParams.get("client_id");
        let scope = searchParams.get("scope");
        // combine scope from scope and id_scope parameters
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
                // check if claims exist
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
        // if login is required, logout and redirect to login page
        const loginReq = searchParams.get("login_required");
        if ((loginReq && loginReq === "true")) {
            logout();
        }
        init();
    }, [])

    // user didn't grant access
    const cancel = async () => {
        const data: { redirect_uri: string } = await cancelConsent(searchParams.toString());
        router.push(data.redirect_uri);
    }
    // clean query parameters
    const createQueryString = useCallback(() => cleanSearchParams(searchParams.toString()), [searchParams])

    // submit consent
    const submitConsent = async () => {
        // if client is know and user selected profile
        if (client && selectedProfile) {
            setSubmitLoading(true);
            // encrypt profile
            const toSend = await encryptConsent(client.rp.id, client.rp.key,
                selectedProfile, client.scopes, selectedClaims);
            const status = await newConsent(toSend);
            // if success, redirect
            if (status === "success") {
                await getRedirect();
            } else {
                setSubmitLoading(false);
            }
        }
    }

    // redirect user to the destination url
    async function getRedirect() {
        const data = `${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/redirect?${createQueryString()}`;
        const link = document.createElement("a");
        link.href = data;
        link.click();
    }


    // Select newly created profile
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

    // Select edited profile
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

    // loading overlay if resources has not been loaded yet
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
