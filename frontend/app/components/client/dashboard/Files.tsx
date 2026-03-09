import { ActionIcon, FileInput, Group, Stack, Text, useComputedColorScheme } from "@mantine/core";
import { useDisclosure } from "@mantine/hooks";
import { IconFileDownload, IconUpload } from "@tabler/icons-react";

export const File = (props: {
    file: File | null,
    setFile: (file: File | null) => void,
    label: string,
    error: boolean
}) => {
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    const onDownload = (file: File) => {
        const link = document.createElement("a");
        const fileUrl = URL.createObjectURL(file);
        link.download = file.name;
        link.href = fileUrl;
        link.click();
    };

    return (
        <Group align="center" justify="flex-start" gap={6}>
            <FileInput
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
