import { Group, Stack } from '@mantine/core';



export function Header({
    children,
}: {
    children: React.ReactNode;
}) {
    return (
        <Stack
            px={128}
            gap={0}
            style={{ backgroundColor: '#191919' }}
        >   
            {children}
        </Stack>
    )
};