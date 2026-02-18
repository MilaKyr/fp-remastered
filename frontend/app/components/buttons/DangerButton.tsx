import { useDisclosure } from "@mantine/hooks";
import { Modal, Stack, Text, Center, Button, ActionIcon } from "@mantine/core";

const DangerButton = (props: {
    modalTitle: string,
    
    onClick: () => void,
    buttonLabel: string,
    modalButtonLabel: string,
    variant?: string,
    description?: string,
}) => {
    const [opened, { open, close }] = useDisclosure(false);
    const variant = props.variant || "outline";
    return (
        <>
        <Modal opened={opened} onClose={close} title={props.modalTitle}>
            <Center pb={20}>
                <Stack>
                    <Text c="red" >This cannot be undone!</Text>
                    {props.description && <Text c="red" fw={700} td={"underline"}>{props.description}</Text> }

                </Stack>

            </Center>
            <Button size="sm"
                onClick={props.onClick}
                color={"red"}
            >{props.modalButtonLabel}</Button>

        </Modal>
        <Button
            onClick={open}
            variant={variant} color="red" radius="md">
            {props.buttonLabel}
        </Button>
        </>
    )
}

const DangerAction = (props: {
    modalTitle: string,
    description: string,
    onClick: () => void,
    buttonLabel: string,
    modalButtonLabel: string,
    Icon: React.ReactNode}
) => {
    const [opened, { open, close }] = useDisclosure(false);
    return (
        <>
        <Modal opened={opened} onClose={close} title={props.modalTitle}>
            <Center pb={20}>
                <Stack>
                    <Text c="red" >This cannot be undone!</Text>
                    <Text c="red" fw={700} td={"underline"}>{props.description}</Text>

                </Stack>

            </Center>
            <Button size="sm"
                onClick={props.onClick}
                color={"red"}
            >{props.modalButtonLabel}</Button>

        </Modal>
        
        <ActionIcon variant="outline" color="red">{props.Icon} </ActionIcon>
        </>
    )
}


export {DangerButton, DangerAction};