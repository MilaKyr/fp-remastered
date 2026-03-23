import { Stack, Text, ActionIcon, Group, Button, TextInput, useComputedColorScheme } from "@mantine/core";
import { UseFormReturnType } from "@mantine/form";
import { randomId } from "@mantine/hooks";
import { IconTrash } from "@tabler/icons-react";

/**
 * Redners the list of redirect URL's 
 * @param addresses list of URL addresses already registered
 * @param form authentication form to submit
 * @param removeUrl function to remove URL from the list
 * @returns 
 */
export const RedirectUrls = (props: {
    addresses: string[],
    form: UseFormReturnType<any>,
    removeUrl: (index: number) => void,
}) => {
    // current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // appropriate gray color
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    return (
        <>
            <Stack gap={5}>
                <Stack gap={0}>
                    <Text size="sm" c={dimmed}>These URL's will be used to redirect users to during authorisation with authorisation code</Text>
                    <Text size="sm" c={dimmed}>Provide at least one!</Text>
                </Stack>

            </Stack>

            {props.addresses.map((id, index) => (
                <Group
                    py={12}
                    w={"100%"}
                    gap={4} key={id} justify="space-between" align="center">
                    <ActionIcon
                        onClick={() => props.removeUrl(index)}
                        variant="subtle"
                        color="red">
                        <IconTrash aria-label="Delete icon" />
                    </ActionIcon>

                    <TextInput required
                        aria-label="Url input place"
                        style={{ width: "94%" }}
                        key={props.form.key(`redirect_urls.${index}.address`)}
                        {...props.form.getInputProps(`redirect_urls.${index}.address`)} />
                </Group>
            ))
            }

            <Group py={12}>
                <Button
                    variant="outline"
                    onClick={() =>
                        props.form.insertListItem('redirect_urls', { address: '', key: randomId() })
                    }>
                    Add URL
                </Button>
            </Group>
        </>
    )
}