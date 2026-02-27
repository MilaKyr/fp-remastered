import React, { Suspense } from 'react';
import '@mantine/core/styles.css';
import '@mantine/tiptap/styles.css';
import '@mantine/notifications/styles.css';
import '@mantine/dropzone/styles.css';
import '@mantine/dates/styles.css';
import '@mantine/charts/styles.css';
import '@mantine/nprogress/styles.css';
import 'react-international-phone/style.css';
import '@mantine/code-highlight/styles.css';
import '@gfazioli/mantine-border-animate/styles.css';
import '@gfazioli/mantine-border-animate/styles.layer.css';
import {
  ColorSchemeScript, MantineProvider, createTheme, mantineHtmlProps } from '@mantine/core';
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
});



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
          content="minimum-scale=1, initial-scale=1, width=device-width, user-scalable=no"
        />
      </head>
      <body>
        <MantineProvider defaultColorScheme="dark" theme={theme}>
           <CodeHighlightAdapterProvider adapter={shikiAdapter}>
          <Notifications position="top-right" zIndex={2077} />
         
          <NavigationProgress />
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
