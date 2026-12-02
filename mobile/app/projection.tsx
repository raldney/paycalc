import React, { memo, useCallback, useMemo } from 'react';
import { FlatList, StyleSheet, Text, View } from 'react-native';
import Decimal from 'decimal.js';
import { router } from 'expo-router';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { ScalePressable } from '../src/components/ScalePressable';
import {
  formatBrl,
  formatSignedBrl,
  MonthSnapshot,
  roundCurrency,
} from '../src/domain/engine';
import { useCalculator } from '../src/state/CalculatorContext';
import {
  HAIRLINE,
  RADIUS,
  SPACING,
  ThemeColors,
  TYPOGRAPHY,
  WEB_MAX_WIDTH,
} from '../src/theme/tokens';
import { useTheme } from '../src/theme/useTheme';

interface MonthRowProps {
  item: MonthSnapshot;
  totalMonths: number;
  maxAbs: number;
  colors: ThemeColors;
}

const MonthRow = memo(function MonthRow({
  item,
  totalMonths,
  maxAbs,
  colors,
}: MonthRowProps) {
  const ending = roundCurrency(item.endingBalance);
  const isNegative = ending.isNegative() && !ending.isZero();
  const ratio = maxAbs > 0 ? Math.min(1, ending.abs().toNumber() / maxAbs) : 0;
  const barPct = `${Math.max(ratio > 0 ? 4 : 0, Math.round(ratio * 100))}%` as const;

  return (
    <View style={[styles.row, { borderBottomColor: colors.border }]}>
      <View style={styles.rowTop}>
        <Text style={[TYPOGRAPHY.captionNumeric, { color: colors.textMuted }]}>
          Mês {item.month}/{totalMonths}
        </Text>
        <Text
          style={[
            TYPOGRAPHY.numeric,
            { color: isNegative ? colors.barNegative : colors.textPrimary },
          ]}
        >
          {formatBrl(ending)}
        </Text>
      </View>

      <View style={[styles.barTrack, { backgroundColor: colors.surfaceSubtle }]}>
        <View
          style={[
            styles.barFill,
            {
              width: barPct,
              backgroundColor: isNegative ? colors.barNegative : colors.barPositive,
            },
          ]}
        />
      </View>

      <View style={styles.rowMeta}>
        <Text style={[TYPOGRAPHY.captionNumeric, { color: colors.textMuted }]}>
          Rend. líq.: {formatSignedBrl(item.yieldEarned)}
        </Text>
        {item.taxPaid.gt(0) ? (
          <Text style={[TYPOGRAPHY.captionNumeric, { color: colors.textMuted }]}>
            IR: {formatBrl(item.taxPaid)}
          </Text>
        ) : null}
      </View>
    </View>
  );
});

export default function ProjectionScreen() {
  const { colors } = useTheme();
  const insets = useSafeAreaInsets();
  const { uiState } = useCalculator();

  const outcome = uiState.status === 'ready' ? uiState.outcome : null;

  const maxAbs = useMemo(() => {
    if (!outcome) return 1;
    let peak = new Decimal(1);
    for (const snap of outcome.monthlyLedger) {
      const abs = snap.endingBalance.abs();
      if (abs.gt(peak)) peak = abs;
    }
    return peak.toNumber();
  }, [outcome]);

  const totalMonths = outcome?.monthlyLedger.length ?? 0;
  const keyExtractor = useCallback((item: MonthSnapshot) => String(item.month), []);

  const renderItem = useCallback(
    ({ item }: { item: MonthSnapshot }) => (
      <MonthRow
        item={item}
        totalMonths={totalMonths}
        maxAbs={maxAbs}
        colors={colors}
      />
    ),
    [colors, maxAbs, totalMonths],
  );

  if (!outcome) {
    return (
      <View style={[styles.emptyContainer, { backgroundColor: colors.background }]}>
        <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}>
          Sem projeção disponível
        </Text>
        <Text
          style={[
            TYPOGRAPHY.caption,
            { color: colors.textMuted, marginTop: SPACING.xs, textAlign: 'center' },
          ]}
        >
          Volte e preencha os dados da compra para gerar a evolução mensal.
        </Text>
        <ScalePressable
          onPress={() => router.back()}
          accessibilityLabel="Voltar para a calculadora"
          style={[styles.emptyButton, { backgroundColor: colors.accent }]}
        >
          <Text
            style={[TYPOGRAPHY.bodyStrong, { color: colors.accentText }]}
            maxFontSizeMultiplier={1.3}
          >
            Voltar para calculadora
          </Text>
        </ScalePressable>
      </View>
    );
  }

  return (
    <View style={[styles.screen, { backgroundColor: colors.background }]}>
      <FlatList
        style={styles.list}
        data={outcome.monthlyLedger}
        keyExtractor={keyExtractor}
        renderItem={renderItem}
        contentContainerStyle={[
          styles.listContent,
          { paddingBottom: insets.bottom + SPACING.xl },
        ]}
        ListHeaderComponent={
          <View
            style={[
              styles.summaryStrip,
              { backgroundColor: colors.surface, borderColor: colors.border },
            ]}
          >
            <View style={styles.summaryItem}>
              <Text style={[TYPOGRAPHY.caption, { color: colors.textMuted }]}>
                Capital (Pix)
              </Text>
              <Text style={[TYPOGRAPHY.numeric, { color: colors.textPrimary }]}>
                {formatBrl(outcome.pixOutflow)}
              </Text>
            </View>
            <View style={styles.summaryItem}>
              <Text style={[TYPOGRAPHY.caption, { color: colors.textMuted }]}>
                Parcela/mês
              </Text>
              <Text style={[TYPOGRAPHY.numeric, { color: colors.textPrimary }]}>
                -{formatBrl(outcome.installmentValue)}
              </Text>
            </View>
            <View style={styles.summaryItem}>
              <Text style={[TYPOGRAPHY.caption, { color: colors.textMuted }]}>
                Saldo final
              </Text>
              <Text
                style={[
                  TYPOGRAPHY.numeric,
                  {
                    color: outcome.futureValueBalance.isNegative()
                      ? colors.barNegative
                      : colors.barPositive,
                  },
                ]}
              >
                {formatSignedBrl(outcome.futureValueBalance)}
              </Text>
            </View>
          </View>
        }
      />
    </View>
  );
}

const styles = StyleSheet.create({
  screen: {
    flex: 1,
  },
  list: {
    width: '100%',
  },
  emptyContainer: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    paddingHorizontal: SPACING.screen,
  },
  emptyButton: {
    marginTop: SPACING.lg,
    minHeight: 48,
    paddingHorizontal: SPACING.xl,
    borderRadius: RADIUS.md,
    alignItems: 'center',
    justifyContent: 'center',
  },
  listContent: {
    width: '100%',
    maxWidth: WEB_MAX_WIDTH,
    alignSelf: 'center',
    paddingHorizontal: SPACING.screen,
    paddingTop: SPACING.md,
  },
  summaryStrip: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    padding: SPACING.lg,
    borderRadius: RADIUS.md,
    borderWidth: 1,
    marginBottom: SPACING.lg,
    gap: SPACING.sm,
  },
  summaryItem: {
    flex: 1,
    gap: 2,
  },
  row: {
    paddingVertical: SPACING.md,
    borderBottomWidth: HAIRLINE,
    gap: SPACING.sm,
  },
  rowTop: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'baseline',
  },
  barTrack: {
    height: 8,
    borderRadius: 4,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    borderRadius: 4,
  },
  rowMeta: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    gap: SPACING.md,
  },
});
