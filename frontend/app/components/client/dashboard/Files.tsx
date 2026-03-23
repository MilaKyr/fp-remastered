import { ActionIcon, FileInput, Group, Text, useComputedColorScheme } from "@mantine/core";
import { IconFileDownload, IconUpload } from "@tabler/icons-react";

/**
 * File component. Shows file input field in the Authorisation page
 * @param file file to display. Can be null
 * @param setFile function to set file
 * @param label input label
 * @param error boolean, if show error under file field
 * @returns 
 */
export const File = (props: {
    file: File | null,
    setFile: (file: File | null) => void,
    label: string,
    error: boolean
}) => {
    // current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // grey color based on current color scheme
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    // Download button functionality
    const onDownload = (file: File) => {
        // create link element
        const link = document.createElement("a");
        // assign file to it
        const fileUrl = URL.createObjectURL(file);
        // add its name
        link.download = file.name;
        link.href = fileUrl;
        // click on it to download
        link.click();
    };

    return (
        <Group align="center" justify="flex-start" gap={6}>
            <FileInput
                id='file-input'
                w={"50%"}
                required
                error={props.error && "Cannot be empty!"}
                value={props.file}
                onChange={props.setFile}
                accept="application/pdf,application/msword, application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                label={props.label}
                description={<Text component="span" size="xs" c={dimmed}>25MB max</Text>}
                leftSection={<IconUpload aria-label="Upload file" />} />
            <ActionIcon mt={props.error ? 25 : 45} disabled={!props.file} onClick={() => props.file && onDownload(props.file)}><IconFileDownload aria-label="Download file" /></ActionIcon>
        </Group>
    )
}
