'use client';

import { ScrollArea} from "@mantine/core";
import ConsentsTable from "@/app/components/consent/ConsentsTable";

export default function Consents() {
    return (
        <ScrollArea>
            <ConsentsTable />
        </ScrollArea>
    )
}