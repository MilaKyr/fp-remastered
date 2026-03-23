'use client';

import { ScrollArea, Stack, Title } from "@mantine/core";
import ConsentsTable from "@/app/components/consent/ConsentsTable";

/**
 * Renders consent table on the page
 */
export default function Consents() {
    return (
        <ScrollArea>
            <Stack justify="space-between" py={12}>
                <Title>Consents</Title>
            </Stack>
            <ConsentsTable />
        </ScrollArea>
    )
}