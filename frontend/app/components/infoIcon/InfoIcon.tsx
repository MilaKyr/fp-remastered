import { Tooltip, useComputedColorScheme } from "@mantine/core";
import { IconInfoCircle } from "@tabler/icons-react";

const InfoIcon = (props: { label: string, iconSize: number }) => {
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    return (
        <Tooltip label={props.label}>
            <IconInfoCircle
                aria-label="Information icon"
                color={computedColorScheme === 'light' ? '#868e96' : "#404041"}
                size={props.iconSize} />
        </Tooltip>
    )
}

export default InfoIcon;
