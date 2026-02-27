import { Title, Text, ActionIcon, Group, Button, TextInput, Select, Tooltip, Switch, Stack } from "@mantine/core";
import { UseFormReturnType } from "@mantine/form";
import { IconTrash } from "@tabler/icons-react";

export const Claims = (props: {
    claims: string[],
    form: UseFormReturnType<any>,
    data: any[],
    addNewClaim: () => void,
    onRemove: (index: number) => void,
}) => {
    return (
        <>
            <Stack gap={5}>
                <Title order={2}>Scope</Title>
                <Text size="sm" c="dimmed">Add the claims you want to have access to. The purpose will be visible to the user.</Text>
            </Stack>

            {props.claims.map((id, index) => (
                <Group key={id} align="end">
                    <Group justify="center" align="center">
                        <ActionIcon
                            mt={20}
                            onClick={() => props.onRemove(index)}
                            variant="subtle"
                            color="red">
                            <IconTrash />
                        </ActionIcon>

                        <Select
                            comboboxProps={{ shadow: 'md' }}
                            data={props.data}
                            required label="Claim"
                            key={props.form.key(`claims.${index}.name`)}
                            {...props.form.getInputProps(`claims.${index}.name`)} />
                    </Group>

                    <TextInput required label="Purpose"
                        key={props.form.key(`claims.${index}.purpose`)}
                        {...props.form.getInputProps(`claims.${index}.purpose`)} />
                    <Tooltip label="User can opt-out. You must show features requiring it!" refProp="rootRef">
                        <Switch label="Mandatory"
                            size="sm"
                            labelPosition="left"
                            key={props.form.key(`claims.${index}.mandatory`)}
                            {...props.form.getInputProps(`claims.${index}.mandatory`, { type: "checkbox" })}
                        />
                    </Tooltip>
                </Group>
            ))}

            <Group>
                <Button
                    variant="outline"
                    onClick={props.addNewClaim}>
                    Add claim
                </Button>
            </Group>
        </>
    )
}