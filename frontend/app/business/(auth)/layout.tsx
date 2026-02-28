'use client'
import React from 'react';
import { Stack } from '@mantine/core';
import { Footer } from '@/app/components/Footer'
import { AuthHeader } from '@/app/components/header/AuthHeader';

export default function AuthLayout({
    children,
}: {
    children: React.ReactNode;
}) {
    return (
        <section className='display: flex; flex-direction: column;'>
            <AuthHeader />
            <Stack style={{ position: "relative" }}>
                {children}
                <Stack style={{ position: "fixed", bottom: 0, width: '100%' }}>
                    <Footer />
                </Stack>
            </Stack>
        </section>
    );
}
