import { ActionIcon, Tooltip, CopyButton as MantineCopyButton } from "@mantine/core"
import { IconCheck, IconCopy } from "@tabler/icons-react"

/**
 * Copy Button
 * @param props value to be copied
 * @returns renders copy button
 */
export const CopyButton = (props: {value: string}) => {
    return (
        <MantineCopyButton value={props.value} timeout={500}>
            {({ copied, copy }) => (
                <Tooltip label={copied ? 'Copied' : 'Copy codes'} withArrow position="right">
                    <ActionIcon color={copied ? 'teal' : 'gray'} variant="subtle" onClick={copy}>
                        {copied ? <IconCheck size={16} aria-label="Icon copied" /> : <IconCopy size={16} aria-label="Icon copy" />}
                    </ActionIcon>
                </Tooltip>
            )}
        </MantineCopyButton>
    )
}