'use client'
import React from 'react';
import { Group } from '@mantine/core';
import Link from 'next/link';
import { NooneLogo, NooneLogoMini } from '@/app/components/Logo';
import { ThemeColorIcon } from '@/app/components/buttons/ThemeColorIcon';
import { Header } from '@/app/components/header/Header';

/**
 * Layout for authorisation pages
 * @param param0 : children components to be rendered inside layout
 * @returns redners layout of the page
 */
export default function AuthLayout({
    children,
}: {
    children: React.ReactNode;
}) {


    return (
        <>
            <header>
                <Header >
                    <Group align="center" justify="space-between" px={128} visibleFrom='sm'>
                        <Link aria-label="Go to main page" href={"/"}>
                            <NooneLogo aria-label="Noone.click logo" />
                        </Link>
                        <ThemeColorIcon />
                    </Group>
                     <Group align="center" justify="space-between" px={64}  py={10} hiddenFrom='sm'>
                        <Link aria-label="Go to main page" href={"/"}>
                            <NooneLogoMini aria-label="Noone.click logo" size={56}/>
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
