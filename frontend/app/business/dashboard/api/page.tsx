'use client'
import { useViewportSize } from "@mantine/hooks";

/**
 * Page with Oauth API documentation
 * Shows the Swagger UI from the backend in an iframe
 */
export default function ApiDoc() {
    const { height, width } = useViewportSize();
    
    return (
        <iframe 
        id='api-docs'
        src={`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/swagger-ui/`}
        width={width-70} height={height} allowFullScreen>
        </iframe>
    )
}