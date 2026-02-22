'use client'
import React from 'react';
import { Button, Image, Group, Stack, ScrollArea } from '@mantine/core';
import Link from 'next/link';
import { Header } from '../components/header/Header';
import { usePathname } from 'next/navigation';
import { Footer } from '../components/Footer';
import { useViewportSize } from '@mantine/hooks';

export default function AuthLayout({
    children,
}: {
    children: React.ReactNode;
}) {

    const { height } = useViewportSize();
    const path = usePathname();
    return (
        <section className='display: flex; flex-direction: column;'>
            <ScrollArea >
                <Header >
                    <Group align="center" justify="space-between">
                        <Link href="/" >
                            <Image
                                w="auto"
                                fit="contain"
                                src='/logoHorisontal-1.png' />
                        </Link>
                        <Button variant="filled" size="md" component={Link} href={path === "/login" ? "/register" : "/login"}>{path === "/login" ? "Register" : "Log in"}</Button>
                    </Group>
                </Header>
                <Stack mih={"100vh"} style={{position: "relative"}}>
                    {children}
                
                <Stack style={{position: "fixed", bottom: 0, width: '100%'}}>
                    <Footer />
                </Stack>
                </Stack>
            </ScrollArea>
        </section>
    );
}
