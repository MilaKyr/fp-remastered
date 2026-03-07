'use client'
import React from 'react';
import { Group } from '@mantine/core';
import Link from 'next/link';
import { NooneLogo } from '@/app/components/Logo';
import { ThemeColorIcon } from '@/app/components/buttons/ThemeColorIcon';
import { Header } from '@/app/components/header/Header';


export default function AuthLayout({
    children,
}: {
    children: React.ReactNode;
}) {


    return (
        <>
            <header>
                <Header >
                    <Group align="center" justify="space-between" px={128}>
                        <Link aria-label="Go to main page" href={"/"}>
                            <NooneLogo aria-label="Noone.click logo" />
                        </Link>
                        <ThemeColorIcon />
                    </Group>
                </Header>
            </header>
            <main className='display: flex; flex-direction: column;' >
                {children}
            </main>
        </>
    );
}
