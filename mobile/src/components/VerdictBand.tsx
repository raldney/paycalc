import React from 'react';
import { StyleSheet, Text, View } from 'react-native';
import { Feather } from '@expo/vector-icons';

import {
  CalculationResult,
  formatBrl,
  formatPct,
  formatSignedBrl,
  parsePtBrDecimal,
} from '../domain/engine';
import { CalculatorUiState } from '../state/CalculatorContext';
import { HAIRLINE, RADIUS, SPACING, TYPOGRAPHY } from '../theme/tokens';
import { useTheme } from '../theme/useTheme';
import { ScalePressable } from './ScalePressable';

interface VerdictBandProps {
  uiState: CalculatorUiState;
  pixDiscountPctRaw: string;
  onPressProjection?: () => void;
}

export function VerdictBand({
  uiState,
  pixDiscountPctRaw,
  onPressProjection,
}: VerdictBandProps) {
  const { colors } = useTheme();

  if (uiState.status === 'incomplete') {
    return (
      <View
        style={[
          styles.container,
          styles.padded,
          { backgroundColor: colors.surface, borderColor: colors.border },
        ]}
      >
        <View style={styles.stateRow}>
          <Feather name="sliders" size={18} color={colors.textMuted} />
          <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}>
            Pronto para calcular
          </Text>
        </View>
        <Text style={[TYPOGRAPHY.caption, { color: colors.textMuted, marginTop: SPACING.xs }]}>
          Preencha o valor da compra e as parcelas acima para ver o veredito.
        </Text>
      </View>
    );
  }

  if (uiState.status === 'invalid') {
    return (
      <View
        style={[
          styles.container,
          styles.padded,
          { backgroundColor: colors.dangerSurface, borderColor: colors.danger },
        ]}
      >
        <View style={styles.stateRow}>
          <Feather name="alert-circle" size={18} color={colors.danger} />
          <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.danger }]}>
            Ajuste os valores
          </Text>
        </View>
        <Text style={[TYPOGRAPHY.caption, { color: colors.danger, marginTop: SPACING.xs }]}>
          {uiState.error}
        </Text>
      </View>
    );
  }

  return (
    <ReadyVerdict
      outcome={uiState.outcome}
      pixDiscountPctRaw={pixDiscountPctRaw}
      onPressProjection={onPressProjection}
    />
  );
}

function ReadyVerdict({
  outcome,
  pixDiscountPctRaw,
  onPressProjection,
}: {
  outcome: CalculationResult;
  pixDiscountPctRaw: string;
  onPressProjection?: () => void;
}) {
  const { colors } = useTheme();

  const meta =
    outcome.verdict === 'card'
      ? {
          badge: 'MELHOR OPÇÃO',
          title: 'Compre no Cartão',
          savingsLabel: 'Você economiza hoje no cartão',
          savingsValue: formatBrl(outcome.presentValueAdvantage.abs()),
          icon: 'credit-card' as const,
          accent: colors.accent,
          surface: colors.accentSurface,
        }
      : outcome.verdict === 'pix'
        ? {
            badge: 'MELHOR OPÇÃO',
            title: 'Pague no Pix',
            savingsLabel: 'Você economiza hoje no Pix',
            savingsValue: formatBrl(outcome.presentValueAdvantage.abs()),
            icon: 'zap' as const,
            accent: colors.pixAccent,
            surface: colors.pixSurface,
          }
        : {
            badge: 'EQUILÍBRIO',
            title: 'Empate, prefira Pix',
            savingsLabel: 'Diferença hoje',
            savingsValue: 'R$ 0,00',
            icon: 'minus-circle' as const,
            accent: colors.tieAccent,
            surface: colors.tieSurface,
          };

  const n = outcome.monthlyLedger.length;
  const hasTax = outcome.totalTaxPaid.gt(0);

  // Break-even threshold bar (visual comparison of store Pix % vs break-even Pix %)
  const currentPixNum = parsePtBrDecimal(pixDiscountPctRaw)?.toNumber() ?? 0;
  const breakEvenNum = Math.max(0, outcome.breakEvenPixDiscountPct.toNumber());
  const scaleMax = Math.max(currentPixNum, breakEvenNum, 1);
  const currentBarPct = `${Math.min(100, Math.max(4, Math.round((currentPixNum / scaleMax) * 100)))}%` as const;
  const breakEvenPosPct = `${Math.min(96, Math.max(4, Math.round((breakEvenNum / scaleMax) * 100)))}%` as const;

  return (
    <View
      style={[
        styles.container,
        { backgroundColor: colors.surface, borderColor: colors.border },
      ]}
      accessibilityRole="summary"
      accessibilityLabel={`${meta.title}. ${meta.savingsLabel}: ${meta.savingsValue}`}
    >
      <View style={styles.padded}>
        <View style={styles.headerRow}>
          <View style={[styles.badgePill, { backgroundColor: meta.surface }]}>
            <Feather name={meta.icon} size={13} color={meta.accent} />
            <Text
              style={[TYPOGRAPHY.section, { color: meta.accent }]}
              maxFontSizeMultiplier={1.3}
            >
              {meta.badge}
            </Text>
          </View>
          <Text
            style={[TYPOGRAPHY.captionNumeric, { color: colors.textSecondary }]}
            maxFontSizeMultiplier={1.3}
          >
            {n}x de {formatBrl(outcome.installmentValue)}
          </Text>
        </View>

        <View style={styles.heroBlock}>
          <Text
            style={[TYPOGRAPHY.title, { color: colors.textPrimary }]}
            numberOfLines={1}
          >
            {meta.title}
          </Text>
          <Text
            style={[TYPOGRAPHY.display, { color: meta.accent, marginTop: SPACING.xs }]}
            numberOfLines={1}
            adjustsFontSizeToFit
          >
            {meta.savingsValue}
          </Text>
          <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary, marginTop: 2 }]}>
            {meta.savingsLabel}
          </Text>
        </View>

        {/* Break-even Pix threshold bar */}
        <View style={styles.thresholdBlock}>
          <View style={styles.thresholdLabels}>
            <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
              Pix p/ empatar: {formatPct(outcome.breakEvenPixDiscountPct)}
            </Text>
            <Text style={[TYPOGRAPHY.captionNumeric, { color: colors.textMuted }]}>
              Loja dá {pixDiscountPctRaw.trim() ? `${pixDiscountPctRaw}%` : '0%'}
            </Text>
          </View>
          <View style={[styles.barTrack, { backgroundColor: colors.surfaceSubtle }]}>
            <View
              style={[
                styles.barFill,
                { width: currentBarPct, backgroundColor: meta.accent },
              ]}
            />
            <View
              style={[
                styles.thresholdMarker,
                { left: breakEvenPosPct, backgroundColor: colors.textPrimary },
              ]}
            />
          </View>
        </View>

        <View style={[styles.divider, { backgroundColor: colors.border }]} />

        <View style={styles.metricsGrid}>
          <View style={styles.metricCell}>
            <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
              Saída no Pix
            </Text>
            <Text style={[TYPOGRAPHY.numeric, { color: colors.textPrimary, marginTop: 2 }]}>
              {formatBrl(outcome.pixOutflow)}
            </Text>
          </View>

          <View style={styles.metricCell}>
            <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
              Saldo ao final de {n}x
            </Text>
            <Text style={[TYPOGRAPHY.numeric, { color: colors.textPrimary, marginTop: 2 }]}>
              {formatSignedBrl(outcome.futureValueBalance)}
            </Text>
          </View>
        </View>

        <View style={[styles.divider, { backgroundColor: colors.border }]} />

        <View style={styles.metricsGrid}>
          <View style={styles.metricCell}>
            <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
              Cashback do cartão
            </Text>
            <Text style={[TYPOGRAPHY.numeric, { color: colors.textPrimary, marginTop: 2 }]}>
              {formatBrl(outcome.totalCashback)}
            </Text>
          </View>

          <View style={styles.metricCell}>
            <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
              IR regressivo
            </Text>
            <Text style={[TYPOGRAPHY.numeric, { color: colors.textPrimary, marginTop: 2 }]}>
              {hasTax ? formatBrl(outcome.totalTaxPaid) : 'Isento'}
            </Text>
          </View>
        </View>
      </View>

      {onPressProjection ? (
        <>
          <View style={[styles.fullDivider, { backgroundColor: colors.border }]} />
          <ScalePressable
            onPress={onPressProjection}
            accessibilityLabel="Ver evolução mês a mês do saldo"
            style={[styles.projectionRow, { backgroundColor: colors.surfaceSubtle }]}
          >
            <View style={styles.projectionLeft}>
              <Feather name="bar-chart-2" size={16} color={colors.accent} />
              <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}>
                Ver evolução mês a mês
              </Text>
            </View>
            <Feather name="chevron-right" size={18} color={colors.textMuted} />
          </ScalePressable>
        </>
      ) : null}
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    borderRadius: RADIUS.lg,
    borderWidth: 1,
    overflow: 'hidden',
  },
  padded: {
    padding: SPACING.lg,
  },
  stateRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: SPACING.sm,
  },
  headerRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: SPACING.sm,
  },
  badgePill: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
    paddingHorizontal: 10,
    paddingVertical: 5,
    borderRadius: RADIUS.sm,
  },
  heroBlock: {
    marginTop: SPACING.md,
  },
  thresholdBlock: {
    marginTop: SPACING.md,
    gap: 6,
  },
  thresholdLabels: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    gap: SPACING.sm,
  },
  barTrack: {
    height: 6,
    borderRadius: 3,
    overflow: 'visible',
    position: 'relative',
  },
  barFill: {
    height: '100%',
    borderRadius: 3,
  },
  thresholdMarker: {
    position: 'absolute',
    top: -3,
    width: 2,
    height: 12,
    borderRadius: 1,
  },
  divider: {
    height: HAIRLINE,
    marginVertical: SPACING.md,
  },
  fullDivider: {
    height: HAIRLINE,
  },
  metricsGrid: {
    flexDirection: 'row',
    gap: SPACING.lg,
  },
  metricCell: {
    flex: 1,
  },
  projectionRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
    minHeight: 52,
  },
  projectionLeft: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: SPACING.sm,
  },
});
