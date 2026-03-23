import { Stack } from '@mantine/core';


/**
 * General header component
 * Sets background
 */
export function Header({
    children,
}: {
    children: React.ReactNode;
}) {
    return (
        <Stack
            gap={0}
            style={{ backgroundColor: '#191919' }}
        >
            {children}
        </Stack>
    )
};