import { Platform, StyleSheet, TextStyle, ViewStyle } from 'react-native';

export type ThemeColors = {
  background: string;
  surface: string;
  surfaceSubtle: string;
  border: string;
  borderStrong: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  accent: string;
  accentSurface: string;
  accentText: string;
  pixAccent: string;
  pixSurface: string;
  tieAccent: string;
  tieSurface: string;
  danger: string;
  dangerSurface: string;
  barPositive: string;
  barNegative: string;
};

export const LIGHT_COLORS: ThemeColors = {
  background: '#F7F7F5',
  surface: '#FFFFFF',
  surfaceSubtle: '#EFEFEA',
  border: '#E4E4DF',
  borderStrong: '#CBCBC4',
  textPrimary: '#141513',
  textSecondary: '#4A4D48',
  textMuted: '#757870',
  accent: '#0D7A5F',
  accentSurface: '#E7F4F0',
  accentText: '#FFFFFF',
  pixAccent: '#A15C07',
  pixSurface: '#FDF3E3',
  tieAccent: '#3B556E',
  tieSurface: '#ECF1F5',
  danger: '#B42318',
  dangerSurface: '#FEECEB',
  barPositive: '#0D7A5F',
  barNegative: '#C26D0A',
};

export const DARK_COLORS: ThemeColors = {
  background: '#0B0C0E',
  surface: '#141619',
  surfaceSubtle: '#1D2024',
  border: '#262A30',
  borderStrong: '#383E47',
  textPrimary: '#F3F4F2',
  textSecondary: '#B3B8B2',
  textMuted: '#7E848C',
  accent: '#22B58E',
  accentSurface: '#102B24',
  accentText: '#071410',
  pixAccent: '#E5A23C',
  pixSurface: '#2B2010',
  tieAccent: '#7CA1C2',
  tieSurface: '#16212B',
  danger: '#F06A60',
  dangerSurface: '#2C1414',
  barPositive: '#22B58E',
  barNegative: '#E5A23C',
};

export const SPACING = {
  xs: 4,
  sm: 8,
  md: 12,
  lg: 16,
  screen: 20,
  xl: 24,
  xxl: 32,
} as const;

export const RADIUS = {
  sm: 8,
  md: 12,
  lg: 16,
} as const;

export const HAIRLINE = StyleSheet.hairlineWidth;

export const TYPOGRAPHY: Record<string, TextStyle> = {
  display: {
    fontSize: 32,
    lineHeight: 38,
    fontWeight: '700',
    letterSpacing: -0.8,
    fontVariant: ['tabular-nums'],
    ...(Platform.OS === 'android' ? { includeFontPadding: false } : {}),
  },
  title: {
    fontSize: 18,
    lineHeight: 24,
    fontWeight: '600',
    letterSpacing: -0.2,
  },
  section: {
    fontSize: 12,
    lineHeight: 16,
    fontWeight: '600',
    letterSpacing: 0.6,
    textTransform: 'uppercase',
  },
  body: {
    fontSize: 15,
    lineHeight: 21,
    fontWeight: '400',
  },
  bodyStrong: {
    fontSize: 15,
    lineHeight: 21,
    fontWeight: '600',
  },
  numeric: {
    fontSize: 16,
    lineHeight: 22,
    fontWeight: '600',
    fontVariant: ['tabular-nums'],
  },
  caption: {
    fontSize: 13,
    lineHeight: 18,
    fontWeight: '400',
  },
  captionNumeric: {
    fontSize: 13,
    lineHeight: 18,
    fontWeight: '500',
    fontVariant: ['tabular-nums'],
  },
};

export const ELEVATION: Record<'none' | 'subtle', ViewStyle> = {
  none: {},
  subtle: {
    shadowColor: '#000000',
    shadowOffset: { width: 0, height: 1 },
    shadowOpacity: 0.06,
    shadowRadius: 4,
    elevation: 2,
  },
};

export const WEB_MAX_WIDTH = 680;
