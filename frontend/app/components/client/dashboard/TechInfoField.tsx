import { ActionIcon, CopyButton, Group, Stack, Tooltip, Text } from "@mantine/core"
import { IconCheck, IconCopy } from "@tabler/icons-react"

export const TechInfoField = (props: {
    text: string;
}) => {
    return (
        <Stack style={{
            borderWidth: 1,
            borderColor: '#ffffff',
            backgroundColor: "#2a2a2a",
            borderRadius: 5,
            padding: 10
        }}>
            <Group justify="flex-end">
                <Text>{props.text}</Text>
                <CopyButton value={props.text} timeout={2000}>
                    {({ copied, copy }) => (
                        <Tooltip label={copied ? 'Copied' : 'Copy'} withArrow position="right">
                            <ActionIcon color={copied ? 'teal' : 'gray'} variant="subtle" onClick={copy}>
                                {copied ? <IconCheck size={16} /> : <IconCopy size={16} />}
                            </ActionIcon>
                        </Tooltip>
                    )}
                </CopyButton>
            </Group>
        </Stack>
    )
}