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
} from '@mantine/core';

import { getScopeInformation } from './actions/crypto';
import { Footer } from "./components/Footer";
import { HeaderMain } from "./components/header/HeaderMain";
import Link from "next/link";

export default function Home() {

  React.useEffect(() => {
    getScopeInformation();
  }, [])

  return (
    <>
    <main>
      <>
      <HeaderMain/>
      <Stack justify="center" align="center">

      
      <Stack  maw={1260}>
        <Stack px={64} py={112} align="center" justify="center" gap={80} >
          <Stack gap={80} align="center" justify="flex-start">
            
          <Group gap={80} align="center" justify="center">

            <Stack w={"50%"} gap={32} align="flex-start" justify="flex-start">

              <Stack gap={24} align="flex-start" justify="flex-start">
                <Title size={56} textWrap="wrap">Zero trust solution to log in everywhere</Title>
                <Text>We put ‘Simple’ in SSO without compromising on privacy or security.</Text>
              </Stack>

              <Group gap={16} align="flex-start" justify="flex-start">
                <Button component={Link} href={"/register"} size="lg">User register</Button>
                <Button component={Link} href={"/business/register"} size="lg" variant="outline">RP register</Button>
              </Group>
            </Stack>

          <AspectRatio ratio={1080 / 720} mx="auto">
            <Image
            w={"auto"}
            src="/mainPicture.png" />
            </AspectRatio>
          </Group>
          </Stack>
        </Stack>
        {/* <Group px={64} py={75} align="center" justify="center" gap={80}>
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
        </Group> */}

        <Stack px={64} py={112} align="center" justify="center" gap={80}>
          <Stack gap={80}>
           <Stack align="center">
              <Title size={56}>Your privacy - secured.</Title>
            </Stack>
          <Group align="flex-start" justify="space-between" gap={48}>
      
            <Stack>
              <Group grow gap={30} justify="space-between">
                <Card
                  mih={450}
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                    <Stack justify="center" align="center">
                    <Image
                    maw={300}
                      mah={270}
                      src="/encryption.png"
                      alt="All data is encrypted so only you can access it, when you need it"
                    />
                    </Stack>
                  </Card.Section>
                  <Title>End-to-end encryption</Title>
                  <Text fw={500} size="lg" mt="md">
                    All data is encrypted so only you can access it, when you need it.
                  </Text>

                </Card>
                <Card
                  mih={450}
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                    <Stack justify="center" align="center">
                        <Image
                         maw={300}
                         mah={270}
                          src="/zero-data.png"
                          alt="No user data is stored or logged by us"
                        />
                    </Stack>
                   
                  </Card.Section>

                  <Title>Zero data gathering</Title>
                  <Text fw={500} size="lg" mt="md">
                    No user data is stored or logged by us, everything you are doing being processed in your browser - by default.
                  </Text>


                </Card>
                 <Card
                  mih={450}
                  shadow="sm"
                  padding="xl">
                  <Card.Section>
                     <Stack justify="center" align="center">
                    <Image
                      maw={300}
                        mah={270}
                      src="/no-tracking.png"
                      alt="No ads, or behavioural tracking"
                    />
                    </Stack>
                  </Card.Section>

                  <Title>No tracking or profiling</Title>
                  <Text fw={500} size="lg" mt="md">
                    No ads, or behavioural tracking — your activity is never monitored or sold.
                  </Text>
                </Card>

              </Group>


              <Group grow gap={30} pt={30} justify="space-between">         
              </Group>
            </Stack>


          </Group>
          </Stack>
        </Stack>

        <Stack px={64} py={75} align="center" justify="center">
          <Stack gap={80}>
            <Stack gap={24}>
              <Stack gap={5}>
                <Title size={56} ta="center">Safeguard your privacy.</Title>
                <Title size={56} ta="center">Strengthen your security.</Title>
              </Stack>
            <Text ta="center">Start using Noone now, and put ‘Simple’ in SSO</Text>
            </Stack>
             <Group gap={16} align="center" justify="center">
                <Button size="lg">User register</Button>
                <Button size="lg" variant="outline">RP register</Button>
              </Group>
          </Stack>
        </Stack>
        
        </Stack>
        </Stack>
      </>
    </main>
     <Footer />
    </>
  )
}
