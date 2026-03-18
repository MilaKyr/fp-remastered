'use client'

import { createShikiAdapter } from '@mantine/code-highlight';

async function loadShiki() {
  const { createHighlighter } = await import('shiki');
  const shiki = await createHighlighter({
    langs: ['javascript', 'rust', 'python', 'shellscript', "json"],
    // You can load supported themes here
    themes: ["andromeeda"],
  });

  return shiki;
}

export const shikiAdapter = createShikiAdapter(loadShiki);