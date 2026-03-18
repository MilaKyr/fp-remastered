import { Modal } from "@mantine/core"

export const BluredModal = (props: {
    opened: boolean,
    onClose: () => void,
    children: React.ReactElement,
    title: string,
}) => {
    return (
        <Modal size="lg" opened={props.opened} onClose={props.onClose} title={props.title}
            overlayProps={{
                backgroundOpacity: 0.55,
                blur: 3,
            }}
            closeButtonProps={{ 'aria-label': 'Close modal' }}>
            {props.children}

        </Modal>
    )
}