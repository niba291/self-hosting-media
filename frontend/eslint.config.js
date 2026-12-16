// https://docs.expo.dev/guides/using-eslint/
const { defineConfig } = require('eslint/config');
const expoConfig = require('eslint-config-expo/flat');

module.exports = defineConfig([
  expoConfig,
  {
    ignores: ['dist/*'],
  },
  {
    files: ['src/components/player/media-player.tsx', 'src/components/player/short-item.tsx'],
    rules: {
      'react-hooks/immutability': 'off',
    },
  },
]);
