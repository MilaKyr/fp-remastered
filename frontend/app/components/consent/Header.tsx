import { Avatar, Flex, Stack, Image, Title } from "@mantine/core"
import { base64Image } from "@/app/components/utils"
import { NooneLogoMini } from "../Logo"

export const ConsentHeader = (props: { clientLogo: string, clientName: string }) => (
    <Stack justify="center" align="center" style={{ margin: 20 }}>
        <Flex gap={'xl'} align={'center'}>
            <NooneLogoMini size={150} aria-label="Noone.click logo"/>
            <Image
                alt="exchanges with"
                radius="md"
                h={100}
                w={100}
                src="/exchange.png"
            />
            <Avatar
                alt={`${props.clientName} logo`}
                h={150}
                w={150}
                src={base64Image(props.clientLogo)}
            />
        </Flex>
        <Title>Allow access for {props.clientName} </Title>
    </Stack>
)
