'use client'
import React from 'react';
import { Stack } from '@mantine/core';
import { Footer } from '../components/footer/Footer';
import { AuthHeader } from '@/app/components/header/AuthHeader';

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
                <AuthHeader />
            </header>
            <main className='display: flex; flex-direction: column;'>

                <Stack style={{ position: "relative" }}>
                    {children}
                </Stack>
            </main>
            <Stack style={{ position: "fixed", bottom: 0, width: '100%' }} visibleFrom='sm'>
                <Footer />
            </Stack>
        </>
    );
}
