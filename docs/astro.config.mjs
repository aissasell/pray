// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// https://astro.build/config
export default defineConfig({
  site: 'https://aissasell.github.io',
  base: '/pray',
  integrations: [
    starlight({
      title: 'pray',
      description: 'Fast Rust CLI for daily Islamic prayer times with Nerd Font icons, timezone-aware countdowns, and Starship prompt integration',
      logo: {
        src: './src/assets/logo.svg',
        alt: 'pray logo',
      },
      customCss: ['./src/styles/custom.css'],
      head: [
        {
          tag: 'link',
          attrs: {
            rel: 'stylesheet',
            href: 'https://cdn.jsdelivr.net/gh/mshaugh/nerdfont-webfonts@v3.3.0/build/symbols-nerd-font-mono.css',
          },
        },
      ],
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/aissasell/pray',
        },
      ],
      sidebar: [
        {
          label: 'Guides',
          items: [
            { label: 'Getting Started', slug: 'guides/getting-started' },
            { label: 'Usage & Locations', slug: 'guides/usage' },
            { label: 'Shell Prompt & Status Bars', slug: 'guides/prompt-integration' },
            { label: 'Icons & Colors', slug: 'guides/icons-and-colors' },
          ],
        },
        {
          label: 'Reference',
          items: [
            { label: 'CLI Options', slug: 'reference/cli' },
            { label: 'Configuration (config.toml)', slug: 'reference/configuration' },
            { label: 'Calculation Methods & Schools', slug: 'reference/methods' },
            { label: 'Caching & Offline Resilience', slug: 'reference/caching' },
          ],
        },
        { label: 'Changelog', slug: 'changelog' },
      ],
    }),
  ],
});
