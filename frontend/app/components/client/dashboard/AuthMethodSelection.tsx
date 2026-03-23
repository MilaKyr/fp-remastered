import { Group, Select, SelectProps, Text, useComputedColorScheme } from "@mantine/core";
import { UseFormReturnType } from "@mantine/form";
import { IconCheck, IconShield, IconShieldCheckFilled, IconShieldHalfFilled, IconShieldOff } from "@tabler/icons-react";

/**
 * Shows the selection field with authentication method options
 * @param form : authorisation form 
 * @returns 
 */
export const AuthMethodSelection = (props: {
    form: UseFormReturnType<any>,
}) => {
    // current color scheme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true })
    // propoer gary color depending on the color scheme
    const dimmed = computedColorScheme === "dark" ? "#868e96" : "#495057";

    // Icons specification for options
    const iconProps = {
        stroke: 1.5,
        color: 'currentColor',
        opacity: 0.6,
        size: 18,
    };


    // Selection options variants
    const icons: Record<string, React.ReactNode> = {
        "Secret Basic": <IconShieldOff {...iconProps} />,
        "Secret POST": <IconShield {...iconProps} />,
        "Secret JWT": <IconShieldHalfFilled {...iconProps} />,
        "Private JWT": <IconShieldCheckFilled {...iconProps} />,
    };

    // redneras all options and their icons
    const renderSelectOption: SelectProps['renderOption'] = ({ option, checked }) => (
        <Group flex="1" gap="xs">
            {icons[option.value]}
            {option.label}
            {checked && <IconCheck style={{ marginInlineStart: 'auto' }} {...iconProps} />}
        </Group>
    );

    return (
        <Select
            required
            description={<Text size="xs" component="span" c={dimmed}>Method you'll be using to verify yourself at /token endpoint</Text>}
            key={props.form.key('auth_method')}
            {...props.form.getInputProps('auth_method')}
            label="Authorisation method"
            data={[
                { value: "Secret Basic", label: "Basic Authorisation header with secret" },
                { value: "Secret POST", label: "Credentials in POST body" },
                { value: "Secret JWT", label: "Json Web Token signed with secret" },
                { value: "Private JWT", label: "Json Web Token signed with private key" }
            ]}
            renderOption={renderSelectOption}
        />
    )

}