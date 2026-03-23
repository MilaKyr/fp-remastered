import { Avatar, Flex, Stack, Image, Title } from "@mantine/core"
import { base64Image } from "@/app/components/utils"
import { NooneLogoMini } from "../Logo"

/**
 * Header on the consent page
 * @param clientLogo RP's logo 
 * @param clientName RP's name
 * @returns 
 */
export const ConsentHeader = (props: { clientLogo: string, clientName: string }) => (
    <Stack justify="center" align="center" style={{ margin: 20 }}>
        <Flex gap={'xl'} align={'center'} visibleFrom="sm" py={50}>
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
        <Title visibleFrom="sm">Allow access for {props.clientName}</Title>
         <Flex gap={'md'} align={'center'} hiddenFrom="sm">
            <NooneLogoMini size={64} aria-label="Noone.click logo mini"/>
            <Image
                alt="exchanges with (mini)"
                radius="md"
                h={30}
                w={30}
                src="/exchange.png"
            />
            <Avatar
                alt={`${props.clientName} logo (mini)`}
                h={64}
                w={64}
                src={base64Image(props.clientLogo)}
            />
        </Flex>
        <Title ta="center" order={2} hiddenFrom="sm">Allow access for {props.clientName}</Title>
    </Stack>
)
