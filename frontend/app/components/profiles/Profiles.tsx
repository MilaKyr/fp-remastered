import React from "react";
import { Group, SimpleGrid, Title, Stack, Button, Text, Flex, Pagination, useComputedColorScheme } from "@mantine/core"
import { IconChevronCompactLeft, IconChevronLeft, IconChevronRight, IconCirclePlusFilled, IconGripHorizontal } from "@tabler/icons-react";
import { ResourceNotFoundError, ServerError, UnauthorisedError } from "@/app/components/errorTypes";
import { deleteProfile, getMyProfiles, } from "@/app/(auth)/utils";
import { useDisclosure } from "@mantine/hooks";
import { ApiProfile } from "@/app/components/profiles/types";
import { ProfileForm } from "@/app/components/profiles/ProfileForm";
import { BluredModal } from "@/app/components/BluredModal";
import { ProfilePreview } from "@/app/components/profiles/ProfilePreview";
import { useRouter } from "next/navigation";
import { decryptProfiles } from "@/app/actions/crypto";
import { nprogress } from "@mantine/nprogress";
import { FilterProfiles } from "@/app/components/consent/Filter";
import { modals } from '@mantine/modals';
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { OnboardingTour } from "@gfazioli/mantine-onboarding-tour";
import { chunk } from "@/app/components/security/utils";


/**
 * Renders available profiles
 */
export default function Profiles() {
    // router for redirection
    const router = useRouter();
    // list of profiles
    const [profiles, setProfiles] = React.useState<ApiProfile[][]>();
    // filtered profiles
    const [filteredProfiles, setFilteredProfiles] = React.useState<ApiProfile[][] | undefined>();
    // visible profiles on the page
    const [visibleProfiles, setVisibleProfiles] = React.useState<ApiProfile[]>();
    // selected profile to edit
    const [selectedToEdit, setSelectedToEdit] = React.useState<string | undefined>();
    // indicator in modal to create a new profile visible
    const [newSeen, { open: openNew, close: closeNew }] = useDisclosure();
    // indicator in modal to edit the profile visible
    const [editSeen, { open: openEdit, close: closeEdit }] = useDisclosure();
    // pagination's current page
    const [activePage, setPage] = React.useState(1);
    // available categories
    const [categories, setCategories] = React.useState<string[]>([]);
    // available genders
    const [gender, setGender] = React.useState<string[]>([]);
    // indicator if show loading overlay during data fetching
    const [isLoading, setLoading] = React.useState(true);
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    /**
     * Renew the list of profiles
     * @returns the new list of profiles, categories and genders
     */
    async function renew(): Promise<{ data: ApiProfile[][], categories: string[], gender: string[] } | undefined> {
        try {
            const profiles = await getMyProfiles();
            const decrypted: ApiProfile[] | null = await decryptProfiles(profiles);
            if (decrypted) {
                const categories = decrypted.map((d) => {
                    return typeof d.category === "string" ? d.category : d.category.Other
                });
                const gender = decrypted.map((d) => {
                    return d.gender ? d.gender.value : "No gender";
                });
                const data = chunk(decrypted, 6);
                return { data, categories, gender }
            }

        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        }
    }

    // intialises the profiles by
    // fetching anf decrypting the profiles
    async function init() {
        try {
            const profiles = await getMyProfiles();
            const decrypted: ApiProfile[] | null = await decryptProfiles(profiles);
            if (decrypted) {
                const categories = decrypted.map((d) => {
                    return typeof d.category === "string" ? d.category : d.category.Other
                });
                const gender = decrypted.map((d) => {
                    return d.gender ? d.gender.value : "No gender";
                });

                const data = chunk(decrypted, 6);
                setProfiles([...data]);
                setVisibleProfiles(data[activePage - 1]);
                setCategories([...new Set(categories)]);
                setGender([...new Set(gender)]);
                setLoading(false);
            }

        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        }
    }

    React.useEffect(() => {
        init();
    }, [])

    /**
     * Deletes the profile
     * @param id profile ID
     */
    const deleteProf = async (id: string) => {
        nprogress.start()
        let _ = await deleteProfile(id);
        const res = await renew();
        if (res) {
            setProfiles(res.data);
            setVisibleProfiles(res.data[activePage - 1]);
            setCategories([...new Set(res.categories)]);
            setGender([...new Set(res.gender)]);
        }

        nprogress.complete();
    }

    /**
     * Selects new profiles
     * @param id profile ID
     */
    const SelectNew = async (id: string) => {
        nprogress.start()
        closeNew();
        await init();
        nprogress.complete();
    }

    /**
     * On select in editing modal
     */
    const SelectEdited = async () => {
        nprogress.start()
        closeEdit();
        const res = await renew();
        if (res) {
            setProfiles(res.data);
            setVisibleProfiles(res.data[activePage - 1]);
            setCategories([...new Set(res.categories)]);
            setGender([...new Set(res.gender)]);
        }
        await init();
        nprogress.complete();
    }

    // filters profile based on gender or category
    const filter = (gender: string | null, category: string | null) => {
        if (profiles) {
            let filteredProfiles = structuredClone(profiles).flat();
            if (gender && category) {
                filteredProfiles = [
                    ...filteredProfiles.filter((profile) => profile.gender?.value === gender && profile.category === category)
                ]
            } else if (gender) {
                if (gender === "No gender") {
                    filteredProfiles = [
                        ...filteredProfiles.filter((profile: ApiProfile) => !profile.gender?.value)
                    ]
                } else {
                    filteredProfiles = [
                        ...filteredProfiles.filter((profile: ApiProfile) => profile.gender?.value === gender)
                    ]
                }

            } else if (category) {
                filteredProfiles = [
                    ...filteredProfiles.filter((profile: ApiProfile) => profile.category === category)
                ]
            }
            const chunckedFiltered = chunk(filteredProfiles, 6);
            setFilteredProfiles(chunckedFiltered);
            setVisibleProfiles(chunckedFiltered[activePage - 1]);
        }

    }
    // resets filter
    const resetFilter = () => {
        if (profiles) {
            setFilteredProfiles(undefined);
            setVisibleProfiles(profiles[activePage - 1]);
        }
    }

    // Delete modal for user confirmation
    const openDeleteModal = (id: string) =>
        modals.openConfirmModal({
            title: 'Delete profile',
            centered: true,
            children: (
                <Text size="sm">
                    Are you sure you want to delete your profile? This action is destructive.
                </Text>
            ),
            labels: { confirm: 'Delete profile', cancel: "Cancel" },
            confirmProps: { color: 'red' },
            onConfirm: async () => {
                nprogress.start()
                await deleteProf(id);
                await init();
                nprogress.complete();
            },
        });

    // loading overlay furing data fetching
    if (isLoading) return <LoadingOverlay />

    return (
        <>
            <BluredModal
                opened={newSeen}
                onClose={closeNew}
                children={<ProfileForm submitLabel="Save" required={new Set()}
                    onSelect={SelectNew} />}
                title="New profile"
            />

            <BluredModal
                opened={editSeen}
                onClose={closeEdit}
                children={<ProfileForm submitLabel="Save" id={selectedToEdit!}
                    required={new Set()}
                    onSelect={SelectEdited} />}
                title="Edit profile"
            />
            <Group justify="space-between" py={12}>
                <Title>Profiles</Title>
                <Flex justify="flex-end">
                    <OnboardingTour.Target id={'step-2'}>
                        <Button aria-label="Create new profile"
                            leftSection={<IconCirclePlusFilled size={20} aria-label="Add icon" />}
                            autoContrast
                            onClick={openNew}
                        >Create new</Button>
                    </OnboardingTour.Target>
                </Flex>
            </Group>
            {profiles && profiles.length > 0 ? (
                <>

                    <Stack py={12}>
                        <FilterProfiles
                            categories={categories}
                            gender={gender}
                            onClick={filter}
                            onReset={resetFilter} />
                    </Stack>

                    {visibleProfiles && visibleProfiles.length == 0 ? (

                        <Stack justify="center" align="center">
                            <Title order={5} c="dimmed">No profiles yet </Title>
                            <Text c="dimmed">Create new one or random... </Text>
                        </Stack>
                    ) : (
                        <>
                            <Stack align="flex-end" my={16}>
                                {filteredProfiles ? (
                                    <Pagination.Root
                                        total={filteredProfiles!.length}
                                        aria-label="Pagination" size={"xs"}
                                        value={activePage} onChange={(value) => {
                                            setPage(value);
                                            setVisibleProfiles(filteredProfiles![value - 1])
                                        }} mt="sm" >
                                        <Group gap={7} mt="xl">
                                            <Pagination.First icon={IconChevronLeft} aria-label="To the start" />
                                            <Pagination.Items dotsIcon={IconGripHorizontal} aria-label="Current page" />
                                            <Pagination.Last icon={IconChevronRight} aria-label="To the end" />
                                        </Group>

                                    </Pagination.Root>
                                ) : profiles ? (
                                    <Pagination.Root total={profiles!.length} size={"xs"} value={activePage} onChange={(value) => {
                                        setPage(value);
                                        setVisibleProfiles(profiles![value - 1])
                                    }} mt="sm">
                                        <Group gap={7} mt="xl">
                                            <Pagination.First icon={IconChevronLeft} aria-label="To the start" />
                                            <Pagination.Items dotsIcon={IconGripHorizontal} aria-label="Current page" />
                                            <Pagination.Last icon={IconChevronRight} aria-label="To the end" />
                                        </Group>
                                    </Pagination.Root>
                                ) : null}
                            </Stack>



                            <SimpleGrid cols={{ base: 1, xs: 1, sm: 1, md: 1, lg: 2, xl: 3 }}>
                                {visibleProfiles && visibleProfiles.map((profile) => {
                                    return (
                                        <ProfilePreview
                                            key={profile.id}
                                            full={true}
                                            id={profile.id}
                                            sharedWith={profile.sharedWith}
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
                                            occupation={profile.occupation?.value}
                                            company={profile.company?.value}
                                            category={typeof (profile.category) === 'string' ? profile.category : profile.category.Other}
                                            editBtn={openEdit}
                                            buttons={
                                                <Group mt={10} align="flex-end">
                                                    <Button onClick={() => openDeleteModal(profile.id)} variant="outline" color="red">Delete</Button>
                                                    <Button onClick={() => {
                                                        setSelectedToEdit(profile.id);
                                                        openEdit();
                                                    }}>Edit</Button>
                                                </Group>
                                            }
                                        />
                                    )
                                })}
                            </SimpleGrid>

                        </>
                    )}
                </>
            ) : (
                <Stack py={20} justify="center" align="center">
                    <Title c="dimmed" order={3}>No profiles yet..</Title>
                    <Text c={computedColorScheme === "dark" ? "#868e96" : "#495057"}>Start by creating new or random profile ☝️</Text>
                </Stack>

            )}
        </>
    )
}