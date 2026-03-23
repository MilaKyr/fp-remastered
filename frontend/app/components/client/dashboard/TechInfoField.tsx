import { Group, Stack, Text, useComputedColorScheme } from "@mantine/core"
import { CopyButton } from "../../buttons/CopyButton";

/**
 * Component to render the fied with text and copy button
 * @param text text to be copied 
 * @returns renders the field with the copy button
 */
export const TechInfoField = (props: {
    text: string;
}) => {
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    
    return (
        <Stack style={{
            borderWidth: 1,
            borderColor: computedColorScheme === "dark" ? '#ffffff' : "#000000",
            backgroundColor: computedColorScheme === "dark" ? "#2a2a2a" : "#dee2e6",
            borderRadius: 5,
            padding: 10
        }}>
            <Group justify="flex-end">
                <Text>{props.text}</Text>
                <CopyButton value={props.text}/>
            </Group>
        </Stack>
    )
}