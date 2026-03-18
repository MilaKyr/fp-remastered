'use client'
import { useViewportSize } from "@mantine/hooks";

export default function ApiDoc() {
    const { height, width } = useViewportSize();
    
    return (
        <iframe src={`${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/swagger-ui/`} 
        className=".swagger-container { background-color: '#000000'; }"
        width={width-70} height={height} allowFullScreen>
        </iframe>
    )
}