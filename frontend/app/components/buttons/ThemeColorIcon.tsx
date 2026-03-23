import { ActionIcon, useComputedColorScheme, useMantineColorScheme, Text, Group } from "@mantine/core"
import { IconSun } from "@tabler/icons-react"
import { BsMoonStarsFill } from "react-icons/bs"

/**
 * Icon indicating light or dark theme
 * @returns renders icon
 */
export const ThemeColorIcon = () => {
    const { setColorScheme } = useMantineColorScheme();
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

    return (
        <ActionIcon
            onClick={() => setColorScheme(computedColorScheme === 'light' ? 'dark' : 'light')}
            variant="subtle"
            color={computedColorScheme === 'light' ? "blue" : "#fff3bf"}
            aria-label="Toggle color scheme"
        >{
                computedColorScheme === 'light' ?<BsMoonStarsFill aria-label="Dark mode"/> : < IconSun aria-label="Light mode"/>
            }
        </ActionIcon>
    )
}