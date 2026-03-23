'use client';

import dayjs from "dayjs";
import relativeTime from "dayjs/plugin/relativeTime";
import {
    Text, Table, Avatar, Group, Button, UnstyledButton,
    LoadingOverlay,
    Stack,
    Title
} from "@mantine/core";
import { IconBan, IconCheck, IconChevronDown, IconChevronUp, IconSelector, IconX } from "@tabler/icons-react";
import { UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { getConsents, revokeConsent } from "@/app/(auth)/utils";
import { ConsentAPI } from '@/app/components/consent/types';
import React from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { nprogress } from "@mantine/nprogress";
import { base64Image } from "@/app/components/utils";
import { modals } from "@mantine/modals";
dayjs.extend(relativeTime);

// Props for table head
interface ThProps {
    children: React.ReactNode;
    reversed: boolean;
    sorted: boolean;
    onSort: () => void;
}

/**
 * Custom table head to sort the data inside it
 * @param children elements to render
 * @param reversed indicator if sorting should be reversed
 * @param sorted indicator if list should be sorted
 * @param onSort values to sort by
 * @returns 
 */
function Th({ children, reversed, sorted, onSort }: ThProps) {
    const Icon = sorted ? (reversed ? IconChevronUp : IconChevronDown) : IconSelector;
    return (
        <Table.Th >
            <Button variant="subtle" onClick={onSort} size="compact-xs"
                rightSection={
                    <Icon size={16} stroke={1.5} aria-label="chevron icon" />
                }>

                {children}
            </Button>
        </Table.Th>
    );
}

/**
 * Sorts data
 * @param data list of consents
 * @param payload object defining the key to sort by and if sorting should be reversed
 * @returns 
 */
function sortData(
    data: ConsentAPI[],
    payload: { sortBy: keyof ConsentAPI; reversed: boolean; }
) {
    const { sortBy } = payload;

    const sorted = [...data].sort((a, b) => {
        if (payload.reversed) {
            if (sortBy === 'createdAt' || sortBy === 'expiresAt') {
                return new Date(b[sortBy]).valueOf() - new Date(a[sortBy]).valueOf();
            }

            if (sortBy === "rp") {
                return (b[sortBy].name).localeCompare(a[sortBy].name);
            }
            return b[sortBy]!.localeCompare(a[sortBy]!);
        }
        if (sortBy === 'createdAt' || sortBy === 'expiresAt') {
            return new Date(a[sortBy]).valueOf() - new Date(b[sortBy]).valueOf();
        }
        if (sortBy === "rp") {
            return (a[sortBy].name).localeCompare(b[sortBy].name);
        }
        return a[sortBy]!.localeCompare(b[sortBy]!);
    });

    return sorted;
}


/**
 * Renders consent table
 */
export default function ConsentsTable() {
    // router to redirect
    const router = useRouter();
    // lifts of consents
    const [consents, setConsents] = React.useState<ConsentAPI[]>([]);
    // sorted consents
    const [sortedData, setSortedData] = React.useState<ConsentAPI[]>([]);
    // sort by key
    const [sortBy, setSortBy] = React.useState<keyof ConsentAPI | null>(null);
    // indicator if should sorting be in reverse order
    const [reverseSortDirection, setReverseSortDirection] = React.useState(false);
    // indicator is loading overlay should be visible
    const [isLoading, setLoading] = React.useState(true);

    async function init() {
        try {
            // requests consents from the backend
            const consents = await getConsents();
            setConsents(consents);
            setSortedData(consents);
            setLoading(false);
        } catch (error) {
            if (error instanceof UnauthorisedError) {
                router.replace(`/login?callbackUrl=/dashboard/consents`);
            } else if (error instanceof ResourceNotFoundError) {
                router.replace("/notFound")
            } else if (error instanceof ServerError) {
                router.replace("/Error")
            }
        }
    }

    // start intialisation
    React.useEffect(() => {
        nprogress.start();
        init();
        nprogress.complete();
    }, [])

    /**
     * Revokes consent
     * @param consentId consent ID
     */
    const revoke = async (consentId: string) => {
        nprogress.start();
        await revokeConsent(consentId);
        init();
        nprogress.complete();
    }

    /**
     * Sorts the consents
     * @param field key to sort by
     */
    const setSorting = (field: keyof ConsentAPI) => {
        if (consents && consents.length > 0) {
            const reversed = field === sortBy ? !reverseSortDirection : false;
            setReverseSortDirection(reversed);
            setSortBy(field);
            setSortedData([...sortData(consents, { sortBy: field, reversed })]);
        }

    };

    // Sorted rows
    const rows = sortedData.map((consent) => (
        <Table.Tr key={consent.id}>
            <Table.Td>
                <UnstyledButton component={Link} href={`/dashboard/consent/${consent.id}`}>
                    <Group><Avatar
                        alt="Copmany logo"
                        name={consent.rp.name}
                        src={base64Image(consent.rp.logo)} />
                        <Text>{consent.rp.name}</Text>
                    </Group>
                </UnstyledButton>
            </Table.Td>
            <Table.Td>{new Date(consent.createdAt).toLocaleDateString()}</Table.Td>
            <Table.Td>
                <Group gap={3}>{consent.status == 'Accepted' ? <IconCheck size={18} color={"green"} aria-label="Icon accepted" /> :
                    consent.status == 'Denied' ? <IconBan aria-label="Icon banned" size={18} color={"red"} /> : <IconX aria-label="Icon close" size={18} color={"red"} />}<Text size={'sm'}>{consent.status}</Text></Group>
            </Table.Td>
            <Table.Td>{
                consent.expiresAt && consent.status == 'Accepted' ? dayjs(consent.expiresAt).from(dayjs()) : ''}</Table.Td>
            <Table.Td>

                <Group visibleFrom="sm">
                    <Button component={Link} href={{ pathname: `/dashboard/consent/${consent.id}` }}>View </Button>
                </Group>
            </Table.Td>
        </Table.Tr>
    )
    )

    // Verifcal rows for mobile users
    const rowsVertical = sortedData.map((consent) => (
        <>
            <Table.Tr key={`${consent.id}-company`}>
                <Table.Th>Company</Table.Th>
                <Table.Td>
                    <UnstyledButton component={Link} href={`/dashboard/consent/${consent.id}`}>
                        <Group><Avatar
                            alt="Copmany logo"
                            name={consent.rp.name}
                            src={base64Image(consent.rp.logo)} />
                            <Text>{consent.rp.name}</Text>
                        </Group>
                    </UnstyledButton>
                </Table.Td>
            </Table.Tr>

            <Table.Tr key={`${consent.id}-date`}>
                <Table.Th>Date</Table.Th>
                <Table.Td>{new Date(consent.createdAt).toLocaleDateString()}</Table.Td>
            </Table.Tr>

            <Table.Tr key={`${consent.id}-status`}>
                <Table.Th>Status</Table.Th>
                <Table.Td>
                    <Group gap={3}>{consent.status == 'Accepted' ? <IconCheck size={18} color={"green"} aria-label="Icon accepted" /> :
                        consent.status == 'Denied' ? <IconBan aria-label="Icon banned" size={18} color={"red"} /> : <IconX aria-label="Icon close" size={18} color={"red"} />}<Text size={'sm'}>{consent.status}</Text></Group>
                </Table.Td>
            </Table.Tr>

            <Table.Tr key={`${consent.id}-expires`}>
                <Table.Th>Expiries in</Table.Th>
                <Table.Td>{
                    consent.expiresAt && consent.status == 'Accepted' ? dayjs(consent.expiresAt).from(dayjs()) : ''}
                </Table.Td>
            </Table.Tr>

            <Table.Tr key={`${consent.id}-action`}>
                <Table.Td colSpan={2}>
                    <Button fullWidth component={Link} href={{ pathname: `/dashboard/consent/${consent.id}` }}>View </Button>
                </Table.Td>
            </Table.Tr>
        </>
    )
    )

    // shows loading overlay during data fetching
    if (isLoading) return <LoadingOverlay />

    // redners consent table if consent list is not empty, or information that there are no consents yet
    return consents && consents.length > 0 ? (
        <>
            <Table verticalSpacing="xs" miw={700} layout="fixed" visibleFrom="sm">
                <Table.Thead>
                    <Table.Tr>
                        <Th
                            sorted={sortBy === 'rp'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('rp')}
                        >
                            Company
                        </Th>
                        <Th
                            sorted={sortBy === 'createdAt'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('createdAt')}
                        >Date
                        </Th>
                        <Th
                            sorted={sortBy === 'status'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('status')}>
                            Status
                        </Th>
                        <Th
                            sorted={sortBy === 'expiresAt'}
                            reversed={reverseSortDirection}
                            onSort={() => setSorting('expiresAt')}>
                            Expiries in
                        </Th>
                        <Table.Th aria-label="Actions"></Table.Th>
                    </Table.Tr>
                </Table.Thead>
                <Table.Tbody>
                    {rows}
                </Table.Tbody>
            </Table>

            <Table variant="vertical" layout="fixed" withTableBorder verticalSpacing="xs" hiddenFrom="sm">
                <Table.Tbody>
                    {rowsVertical}
                </Table.Tbody>
            </Table>

        </>


    ) : (
        <Stack justify="center" align="center" my={25}>
            <Title order={5} c="dimmed">You have not given any consents yet...</Title>
        </Stack>
    )
}
