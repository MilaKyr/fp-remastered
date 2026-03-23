import { LoadingOverlay as LoadingOverlayMantine } from "@mantine/core";

/**
 * Loading overlay
 */
const LoadingOverlay = () => (
    <LoadingOverlayMantine visible zIndex={1000} overlayProps={{ radius: "sm", blur: 2 }} />
)

export default LoadingOverlay;