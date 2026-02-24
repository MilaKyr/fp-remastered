import { Tooltip, useComputedColorScheme } from "@mantine/core";
import { IconInfoCircle } from "@tabler/icons-react";
import { useColorScheme } from "@mantine/hooks";

const InfoIcon = (props: {label: string, iconSize: number}) => {
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    return (
    <Tooltip label={props.label}>
        <IconInfoCircle 
        color={computedColorScheme === 'light' ? '#868e96' : "#404041"} 
        size={props.iconSize}/>
    </Tooltip>
)}

export default InfoIcon;
