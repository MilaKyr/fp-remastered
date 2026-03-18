'use client'
import React from 'react';
import { Stack } from '@mantine/core';
import { Footer } from '@/app/components/footer/Footer'
import { AuthHeader } from '@/app/components/header/AuthHeader';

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
        </>
    );
}
