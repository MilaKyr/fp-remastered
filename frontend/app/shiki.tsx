'use client'

import { createShikiAdapter } from '@mantine/code-highlight';

/**
 * Code styles 
 */
async function loadShiki() {
  const { createHighlighter } = await import('shiki');
  const shiki = await createHighlighter({
    // languages
    langs: ['javascript', 'rust', 'python', 'shellscript', "json"],
    // themes
    themes: ["andromeeda"],
  });

  return shiki;
}

export const shikiAdapter = createShikiAdapter(loadShiki);