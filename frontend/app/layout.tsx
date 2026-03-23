import React, { Suspense } from 'react';
import '@mantine/core/styles.css';
import '@mantine/code-highlight/styles.css';
import '@mantine/notifications/styles.css';
import '@mantine/dropzone/styles.css';
import '@mantine/dates/styles.css';
import '@mantine/charts/styles.css';
import '@mantine/nprogress/styles.css';
import 'react-international-phone/style.css';
import '@gfazioli/mantine-border-animate/styles.css';
import '@gfazioli/mantine-border-animate/styles.layer.css';
import '@gfazioli/mantine-onboarding-tour/styles.css';
import {
  ColorSchemeScript, MantineProvider, createTheme, mantineHtmlProps
} from '@mantine/core';
import { ModalsProvider } from '@mantine/modals';
import { Notifications } from '@mantine/notifications';
import { NavigationProgress } from '@mantine/nprogress';
import { CodeHighlightAdapterProvider } from '@mantine/code-highlight';
import { shikiAdapter } from './shiki';

export const metadata = {
  title: 'NoOne',
  description: 'Private identity provider',
};

const theme = createTheme({
  autoContrast: true,
  focusRing: "auto"
});

/**
 * Main layout for all pages
 * Loads mantine provdes
 */
export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {

  return (
    <html lang="en" {...mantineHtmlProps}>
      <head>
        <ColorSchemeScript />
        <meta
          name="viewport"
          content="width=device-width, initial-scale=1"
        />
      </head>
      <body>
        <MantineProvider defaultColorScheme="dark" theme={theme}>
          <CodeHighlightAdapterProvider adapter={shikiAdapter}>
            <Notifications position="top-right" zIndex={2077} />
            <NavigationProgress aria-label='Request progress bar'/>
            <ModalsProvider>

              <Suspense>

                {children}

              </Suspense>

            </ModalsProvider>
          </CodeHighlightAdapterProvider>
        </MantineProvider>

      </body>

    </html>
  );
}
