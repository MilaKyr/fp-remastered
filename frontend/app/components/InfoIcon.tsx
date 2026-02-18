import { Tooltip } from "@mantine/core";
import { IconInfoCircle } from "@tabler/icons-react";
import { useColorScheme } from "@mantine/hooks";

const InfoIcon = (props: {label: string, iconSize: number}) => {
    const theme = useColorScheme();

    return (
    <Tooltip label={props.label}>
        <IconInfoCircle 
        color={theme === 'light' ? '#868e96' : "#dee2e6"} 
        size={props.iconSize}/>
    </Tooltip>
)}

export default InfoIcon;
