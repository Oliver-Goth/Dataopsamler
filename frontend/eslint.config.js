import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import reactHooksPlugin from 'eslint-plugin-react-hooks';
import prettierPlugin from 'eslint-plugin-prettier';
import prettierConfig from 'eslint-config-prettier';

export default tseslint.config(
  // Ignore patterns
  { ignores: ['dist/', 'node_modules/', '*.config.{js,ts}'] },

  // Base JS rules
  js.configs.recommended,

  // TypeScript recommended
  ...tseslint.configs.recommended,

  // TypeScript + React source files
  {
    files: ['src/**/*.{ts,tsx}'],
    plugins: {
      'react-hooks': reactHooksPlugin,
      prettier: prettierPlugin,
    },
    rules: {
      // TypeScript
      '@typescript-eslint/no-unused-vars': ['warn', { argsIgnorePattern: '^_' }],
      '@typescript-eslint/no-explicit-any': 'warn',

      // React hooks
      ...reactHooksPlugin.configs.recommended.rules,

      // Prettier as ESLint rule (format errors = lint errors)
      'prettier/prettier': 'warn',

      // Turn off rules that conflict with Prettier
      ...prettierConfig.rules,
    },
  },
);
