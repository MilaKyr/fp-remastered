'use client';

import React from "react";
import {
  Button,
  Group,
  Text,
  Title,
  Stack,
  Image,
  AspectRatio,
  Card,
  ActionIcon,
  Flex,
  useMantineColorScheme,
  useComputedColorScheme,
} from '@mantine/core';

import styles from "./page.module.css";
import { HeaderMain } from "./components/header/HeaderMain";
import { getScopeInformation } from './actions/crypto';
import { Footer } from "./components/Footer";
import { Header } from "./components/header/Header";
import Link from "next/link";
import { IconBrandGithub, IconMoon, IconSun } from "@tabler/icons-react";

export default function Home() {
  const { setColorScheme } = useMantineColorScheme();
  const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });

  React.useEffect(() => {
    getScopeInformation();
  }, [])

  return (
    <main>
      
      <Header >
        <Group align="center" justify="space-between">

        <Group  align="center" justify="center">
          <Link href="/" >
          <Image
            w="auto"
            fit="contain"
            src='/logoHorisontal-1.png' />
        </Link>
        </Group>
        
        <Group gap={32}>
        <Group align="center"
          wrap="wrap">

          <ActionIcon
            onClick={() => setColorScheme(computedColorScheme === 'light' ? 'dark' : 'light')}
            variant="default"
            size="xl"
            aria-label="Toggle color scheme"
          >{
              computedColorScheme === 'light' ? <IconSun /> : <IconMoon />
            }
          </ActionIcon>
          <Button size="md" leftSection={<IconBrandGithub size={20} />} variant="default">
            Github
          </Button>
        </Group> 
        <Group align="center">
          <Button size="md" autoContrast variant="filled" component={Link} href="/login">Log in</Button>
          <Button size="md" autoContrast variant="outline" component={Link} href="/register">Sign up</Button>
        
        </Group>
        </Group>
        </Group>
      </Header>
      <>

        <Group px={64} py={75} align="center" justify="center" gap={80}>


          <Group  gap={80} >
            <Stack gap={32}>
              <Stack gap={24}>
                <Title>Zero trust solution to log in everywhere</Title>
                <Text>We put ‘Simple’ in SSO without compromising on privacy or security.</Text>
              </Stack>
              <Group gap={16}>
                <Button>User register</Button>
                <Button variant="outline">RP register</Button>
              </Group>
            </Stack>


            <Image
              h={300}
              w={450}
              radius={"xl"}
              src="https://raw.githubusercontent.com/mantinedev/mantine/master/.demo/images/bg-6.png" />

          </Group>
        </Group>

        <Group px={64} py={75} align="center" justify="center" gap={80}>
          <Stack align="center"  >
            <Title>Watch to know more</Title>

            <AspectRatio ratio={16 / 9}>
              <iframe
                height="500"
                src="https://www.youtube.com/embed/mzJ4vCjSt28"
                title="YouTube video player"
                style={{ border: 0, }}
                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                allowFullScreen
              />
            </AspectRatio>
          </Stack>
        </Group>

        <Group px={64} py={75} align="center" justify="center" gap={80}>
          <Group align="flex-start" justify="space-between">
            <Stack w={"20%"}>
              <Title>Your privacy -</Title>
              <Title>secured.</Title>
            </Stack>
            <Stack w={"70%"}>
              <Group grow gap={30} justify="space-between">
                <Card
                  w={"45%"}
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                    <Image
                      src="https://images.unsplash.com/photo-1579227114347-15d08fc37cae?ixid=MnwxMjA3fDB8MHxwaG90by1wYWdlfHx8fGVufDB8fHx8&ixlib=rb-1.2.1&auto=format&fit=crop&w=2550&q=80"
                      alt="No way!"
                    />
                  </Card.Section>

                  <Text fw={500} size="lg" mt="md">
                    You&apos;ve won a million dollars in cash!
                  </Text>

                </Card>
                <Card
                  w={"45%"}
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                    <Image
                      src="https://images.unsplash.com/photo-1579227114347-15d08fc37cae?ixid=MnwxMjA3fDB8MHxwaG90by1wYWdlfHx8fGVufDB8fHx8&ixlib=rb-1.2.1&auto=format&fit=crop&w=2550&q=80"
                      alt="No way!"
                    />
                  </Card.Section>

                  <Text fw={500} size="lg" mt="md">
                    You&apos;ve won a million dollars in cash!
                  </Text>


                </Card>
              </Group>


              <Group grow gap={30} pt={30} justify="space-between">

                <Card
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                    <Image
                      src="https://images.unsplash.com/photo-1579227114347-15d08fc37cae?ixid=MnwxMjA3fDB8MHxwaG90by1wYWdlfHx8fGVufDB8fHx8&ixlib=rb-1.2.1&auto=format&fit=crop&w=2550&q=80"
                      alt="No way!"
                    />
                  </Card.Section>

                  <Text fw={500} size="lg" mt="md">
                    You&apos;ve won a million dollars in cash!
                  </Text>
                </Card>
                <Card
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                    <Image
                      src="https://images.unsplash.com/photo-1579227114347-15d08fc37cae?ixid=MnwxMjA3fDB8MHxwaG90by1wYWdlfHx8fGVufDB8fHx8&ixlib=rb-1.2.1&auto=format&fit=crop&w=2550&q=80"
                      alt="No way!"
                    />
                  </Card.Section>

                  <Text fw={500} size="lg" mt="md">
                    You&apos;ve won a million dollars in cash!
                  </Text>
                </Card>
              </Group>
            </Stack>


          </Group>
        </Group>
        <Footer />
      </>
    </main>
  )
}
