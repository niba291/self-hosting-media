// https://docs.expo.dev/guides/using-eslint/
const { defineConfig } = require('eslint/config');
const expoConfig = require('eslint-config-expo/flat');

module.exports = defineConfig([
  expoConfig,
  {
    ignores: ['dist/*'],
  },
  {
    files: [
      'src/components/player/short-player.tsx',
      'src/hooks/use-media-player.ts',
    ],
    rules: {
      'react-hooks/immutability': 'off',
    },
  },
]);
