import { render as testingLibraryRender } from '@testing-library/react';
import { createTheme, MantineProvider } from '@mantine/core';
export * from '@testing-library/react';



export function renderLight(ui: React.ReactNode) {
  return testingLibraryRender(<>{ui}</>, {
    wrapper: ({ children }: { children: React.ReactNode }) => (
      <MantineProvider defaultColorScheme='light' env="test">{children}</MantineProvider>
    ),
  });
}

export function renderDark(ui: React.ReactNode) {
  return testingLibraryRender(<>{ui}</>, {
    wrapper: ({ children }: { children: React.ReactNode }) => (
      <MantineProvider defaultColorScheme='dark'  env="test">{children}</MantineProvider>
    ),
  });
}