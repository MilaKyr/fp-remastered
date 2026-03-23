import { Title, Image, Button, Stack, Text, useComputedColorScheme } from "@mantine/core";

/**
 * Error component
 * @param resetFunc function to call to reset
 */
export const Error = (props: {resetFunc: () => void}) => {
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    return (
        <Stack pt={20} justify='center' align='center'>
            <Title>Oops...</Title>
            <Image w="auto" src={computedColorScheme === "light" ? "/500-light.png" : "/500-dark.png"} />
            <Text size="xl">Something went wrong, but we're working on it!</Text>
            <Button
                onClick={
                    () => props.resetFunc()
                }
            >
                Try again
            </Button>
        </Stack>
    )
}