import React, { useLayoutEffect, useMemo, useRef, useState } from 'react';
import {
  InputAccessoryView,
  Keyboard,
  KeyboardAvoidingView,
  Platform,
  Pressable,
  ScrollView,
  StyleSheet,
  Switch,
  Text,
  TextInput,
  View,
} from 'react-native';
import * as Haptics from 'expo-haptics';
import { router, useNavigation } from 'expo-router';
import { Feather } from '@expo/vector-icons';
import Animated, {
  FadeIn,
  useAnimatedStyle,
  useReducedMotion,
  useSharedValue,
  withTiming,
} from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { ScalePressable } from '../src/components/ScalePressable';
import { VerdictBand } from '../src/components/VerdictBand';
import { useCalculator } from '../src/state/CalculatorContext';
import {
  HAIRLINE,
  RADIUS,
  SPACING,
  TYPOGRAPHY,
  WEB_MAX_WIDTH,
} from '../src/theme/tokens';
import { useTheme } from '../src/theme/useTheme';

type TextInputRef = React.ComponentRef<typeof TextInput>;

const QUICK_INSTALLMENTS = ['3', '6', '10', '12'] as const;
const NUMPAD_ACCESSORY_ID = 'paycalc-numpad-bar';

function triggerSelectionHaptic() {
  if (Platform.OS !== 'web') {
    Haptics.selectionAsync().catch(() => {});
  }
}

function triggerLightHaptic() {
  if (Platform.OS !== 'web') {
    Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light).catch(() => {});
  }
}

export default function CalculatorScreen() {
  const { colors } = useTheme();
  const insets = useSafeAreaInsets();
  const navigation = useNavigation();
  const reducedMotion = useReducedMotion();

  const {
    totalValue,
    pixDiscountPct,
    installments,
    rateBasis,
    ratePct,
    cashbackPct,
    applyIr,
    profiles,
    activeProfileId,
    companionRateHint,
    uiState,
    setTotalValue,
    setPixDiscountPct,
    setInstallments,
    setRatePct,
    setCashbackPct,
    setApplyIr,
    switchRateBasis,
    selectProfile,
    reset,
  } = useCalculator();

  const [isRateExpanded, setIsRateExpanded] = useState(false);
  const chevronRotation = useSharedValue(0);

  const totalValueRef = useRef<TextInputRef>(null);
  const pixDiscountRef = useRef<TextInputRef>(null);
  const installmentsRef = useRef<TextInputRef>(null);
  const ratePctRef = useRef<TextInputRef>(null);
  const cashbackPctRef = useRef<TextInputRef>(null);

  const chevronStyle = useAnimatedStyle(() => ({
    transform: [{ rotate: `${chevronRotation.value}deg` }],
  }));

  function toggleRateDrawer() {
    triggerSelectionHaptic();
    const next = !isRateExpanded;
    setIsRateExpanded(next);
    if (reducedMotion) {
      chevronRotation.value = next ? 180 : 0;
    } else {
      chevronRotation.value = withTiming(next ? 180 : 0, { duration: 180 });
    }
  }

  useLayoutEffect(() => {
    navigation.setOptions({
      headerRight: () => (
        <Pressable
          onPress={() => router.push('/profiles')}
          hitSlop={10}
          accessibilityRole="button"
          accessibilityLabel="Gerenciar perfis de cartão"
          style={styles.headerAction}
        >
          <Feather name="sliders" size={20} color={colors.textPrimary} />
        </Pressable>
      ),
    });
  }, [colors.textPrimary, navigation]);

  const activeProfile = useMemo(
    () => profiles.find((p) => p.id === activeProfileId) ?? null,
    [activeProfileId, profiles],
  );

  const rateSummary = useMemo(() => {
    if (rateBasis === 'annual_gross') {
      return `${ratePct || '0'}% a.a. \u00B7 ${applyIr ? 'IR reg.' : 'Isento'} \u00B7 CB ${cashbackPct || '0'}%`;
    }
    return `${ratePct || '0'}% a.m. líq. \u00B7 CB ${cashbackPct || '0'}%`;
  }, [applyIr, cashbackPct, rateBasis, ratePct]);

  return (
    <KeyboardAvoidingView
      style={[styles.flex, { backgroundColor: colors.background }]}
      behavior={Platform.OS === 'ios' ? 'padding' : undefined}
      keyboardVerticalOffset={Platform.OS === 'ios' ? insets.top + 44 : 0}
    >
      <ScrollView
        style={styles.flex}
        keyboardDismissMode={Platform.OS === 'ios' ? 'interactive' : 'on-drag'}
        keyboardShouldPersistTaps="handled"
        contentContainerStyle={[
          styles.scrollContent,
          { paddingBottom: insets.bottom + SPACING.xl },
        ]}
      >
        <View style={styles.container}>
          {/* 1. Primary Purchase Inputs (FIRST, above the fold) */}
          <View style={styles.sectionHeader}>
            <Text style={[TYPOGRAPHY.section, { color: colors.textMuted }]}>
              Dados da compra
            </Text>
            <Pressable
              onPress={() => {
                triggerLightHaptic();
                reset();
                totalValueRef.current?.focus();
              }}
              hitSlop={12}
              accessibilityRole="button"
              accessibilityLabel="Limpar campos da compra"
              style={styles.clearButton}
            >
              <Text
                style={[TYPOGRAPHY.caption, { color: colors.accent }]}
                maxFontSizeMultiplier={1.3}
              >
                Limpar
              </Text>
            </Pressable>
          </View>

          <View
            style={[
              styles.group,
              { backgroundColor: colors.surface, borderColor: colors.border },
            ]}
          >
            {/* Hero Amount Row */}
            <Pressable
              onPress={() => totalValueRef.current?.focus()}
              style={styles.fieldRow}
              accessibilityRole="none"
            >
              <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                Valor total
              </Text>
              <View style={styles.affixRow}>
                <Text style={[TYPOGRAPHY.numeric, { color: colors.textMuted }]}>R$</Text>
                <TextInput
                  ref={totalValueRef}
                  value={totalValue}
                  onChangeText={setTotalValue}
                  keyboardType="decimal-pad"
                  returnKeyType="next"
                  submitBehavior="submit"
                  onSubmitEditing={() => pixDiscountRef.current?.focus()}
                  selectTextOnFocus
                  clearButtonMode="while-editing"
                  inputAccessoryViewID={Platform.OS === 'ios' ? NUMPAD_ACCESSORY_ID : undefined}
                  placeholder="1000,00"
                  placeholderTextColor={colors.textMuted}
                  accessibilityLabel="Valor total em reais"
                  style={[styles.heroInput, { color: colors.textPrimary }]}
                />
              </View>
            </Pressable>

            <View style={[styles.hairline, { backgroundColor: colors.border }]} />

            {/* 50/50 Split: Desconto Pix | Parcelas */}
            <View style={styles.splitRow}>
              <Pressable
                onPress={() => pixDiscountRef.current?.focus()}
                style={[styles.fieldRow, styles.flex]}
                accessibilityRole="none"
              >
                <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                  Desconto Pix
                </Text>
                <View style={styles.affixRow}>
                  <TextInput
                    ref={pixDiscountRef}
                    value={pixDiscountPct}
                    onChangeText={setPixDiscountPct}
                    keyboardType="decimal-pad"
                    returnKeyType="next"
                    submitBehavior="submit"
                    onSubmitEditing={() => installmentsRef.current?.focus()}
                    selectTextOnFocus
                    inputAccessoryViewID={Platform.OS === 'ios' ? NUMPAD_ACCESSORY_ID : undefined}
                    placeholder="0,00"
                    placeholderTextColor={colors.textMuted}
                    accessibilityLabel="Percentual de desconto no Pix"
                    style={[styles.inlineInput, TYPOGRAPHY.numeric, { color: colors.textPrimary }]}
                  />
                  <Text style={[TYPOGRAPHY.numeric, { color: colors.textMuted }]}>%</Text>
                </View>
              </Pressable>

              <View style={[styles.verticalHairline, { backgroundColor: colors.border }]} />

              <Pressable
                onPress={() => installmentsRef.current?.focus()}
                style={[styles.fieldRow, styles.flex]}
                accessibilityRole="none"
              >
                <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                  Parcelas
                </Text>
                <View style={styles.affixRow}>
                  <TextInput
                    ref={installmentsRef}
                    value={installments}
                    onChangeText={setInstallments}
                    keyboardType="number-pad"
                    returnKeyType={isRateExpanded ? 'next' : 'done'}
                    submitBehavior={isRateExpanded ? 'submit' : 'blurAndSubmit'}
                    onSubmitEditing={() => {
                      if (isRateExpanded) {
                        ratePctRef.current?.focus();
                      } else {
                        Keyboard.dismiss();
                      }
                    }}
                    selectTextOnFocus
                    inputAccessoryViewID={Platform.OS === 'ios' ? NUMPAD_ACCESSORY_ID : undefined}
                    placeholder="10"
                    placeholderTextColor={colors.textMuted}
                    accessibilityLabel="Número de parcelas"
                    style={[styles.inlineInput, TYPOGRAPHY.numeric, { color: colors.textPrimary }]}
                  />
                  <Text style={[TYPOGRAPHY.numeric, { color: colors.textMuted }]}>x</Text>
                </View>
              </Pressable>
            </View>

            <View style={[styles.hairline, { backgroundColor: colors.border }]} />

            {/* Quick Installment Presets (1-tap checkout speed) */}
            <View style={styles.quickChipsRow}>
              {QUICK_INSTALLMENTS.map((preset) => {
                const selected = installments.trim() === preset;
                return (
                  <Pressable
                    key={preset}
                    onPress={() => {
                      triggerSelectionHaptic();
                      setInstallments(preset);
                    }}
                    hitSlop={4}
                    accessibilityRole="button"
                    accessibilityLabel={`Selecionar ${preset} parcelas`}
                    accessibilityState={{ selected }}
                    style={[
                      styles.quickChip,
                      {
                        backgroundColor: selected
                          ? colors.accentSurface
                          : colors.surfaceSubtle,
                        borderColor: selected ? colors.accent : colors.border,
                      },
                    ]}
                  >
                    <Text
                      style={[
                        TYPOGRAPHY.captionNumeric,
                        { color: selected ? colors.accent : colors.textSecondary },
                      ]}
                      maxFontSizeMultiplier={1.3}
                    >
                      {preset}x
                    </Text>
                  </Pressable>
                );
              })}
            </View>
          </View>

          {/* 2. Collapsible Rate, IR & Card Adjustments (compact ~56pt collapsed) */}
          <View
            style={[
              styles.group,
              { backgroundColor: colors.surface, borderColor: colors.border },
            ]}
          >
            <Pressable
              onPress={toggleRateDrawer}
              accessibilityRole="button"
              accessibilityLabel="Ajustar rendimento, cashback e imposto de renda"
              accessibilityState={{ expanded: isRateExpanded }}
              style={styles.drawerHeader}
            >
              <View style={styles.drawerSummary}>
                <Text
                  style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}
                  numberOfLines={1}
                >
                  {activeProfile ? activeProfile.name : 'Taxa personalizada'}
                </Text>
                <Text
                  style={[TYPOGRAPHY.captionNumeric, { color: colors.textMuted }]}
                  numberOfLines={1}
                >
                  {rateSummary}
                </Text>
              </View>
              <View style={styles.drawerRight}>
                <Text
                  style={[TYPOGRAPHY.caption, { color: colors.accent }]}
                  maxFontSizeMultiplier={1.3}
                >
                  {isRateExpanded ? 'Fechar' : 'Ajustar'}
                </Text>
                <Animated.View style={chevronStyle}>
                  <Feather name="chevron-down" size={16} color={colors.accent} />
                </Animated.View>
              </View>
            </Pressable>

            {isRateExpanded ? (
              <Animated.View entering={reducedMotion ? undefined : FadeIn.duration(150)}>
                <View style={[styles.hairline, { backgroundColor: colors.border }]} />

                {/* Saved Profile Pills (coupled directly to the settings they mutate) */}
                <ScrollView
                  horizontal
                  showsHorizontalScrollIndicator={false}
                  contentContainerStyle={styles.profileStrip}
                >
                  {profiles.map((profile) => {
                    const selected = profile.id === activeProfileId;
                    return (
                      <ScalePressable
                        key={profile.id}
                        onPress={() => {
                          triggerSelectionHaptic();
                          selectProfile(profile.id);
                        }}
                        accessibilityLabel={`Aplicar perfil ${profile.name}`}
                        accessibilityState={{ selected }}
                        style={[
                          styles.profilePill,
                          {
                            backgroundColor: selected ? colors.accent : colors.surfaceSubtle,
                            borderColor: selected ? colors.accent : colors.border,
                          },
                        ]}
                      >
                        <Text
                          style={[
                            TYPOGRAPHY.captionNumeric,
                            { color: selected ? colors.accentText : colors.textSecondary },
                          ]}
                          maxFontSizeMultiplier={1.3}
                        >
                          {profile.name}
                        </Text>
                      </ScalePressable>
                    );
                  })}
                </ScrollView>

                <View style={[styles.hairline, { backgroundColor: colors.border }]} />

                {/* Segmented Rate Basis Control (>= 44pt target) */}
                <View style={styles.segmentedWrapper}>
                  <View
                    style={[
                      styles.segmentedTrack,
                      { backgroundColor: colors.surfaceSubtle },
                    ]}
                  >
                    <Pressable
                      onPress={() => {
                        triggerSelectionHaptic();
                        switchRateBasis('annual_gross');
                      }}
                      accessibilityRole="button"
                      accessibilityLabel="Usar taxa CDI anual bruta"
                      accessibilityState={{ selected: rateBasis === 'annual_gross' }}
                      style={[
                        styles.segmentedOption,
                        rateBasis === 'annual_gross'
                          ? { backgroundColor: colors.surface }
                          : null,
                      ]}
                    >
                      <Text
                        style={[
                          TYPOGRAPHY.captionNumeric,
                          {
                            color:
                              rateBasis === 'annual_gross'
                                ? colors.textPrimary
                                : colors.textMuted,
                          },
                        ]}
                        maxFontSizeMultiplier={1.3}
                      >
                        CDI % a.a.
                      </Text>
                    </Pressable>

                    <Pressable
                      onPress={() => {
                        triggerSelectionHaptic();
                        switchRateBasis('monthly_net');
                      }}
                      accessibilityRole="button"
                      accessibilityLabel="Usar taxa mensal líquida"
                      accessibilityState={{ selected: rateBasis === 'monthly_net' }}
                      style={[
                        styles.segmentedOption,
                        rateBasis === 'monthly_net'
                          ? { backgroundColor: colors.surface }
                          : null,
                      ]}
                    >
                      <Text
                        style={[
                          TYPOGRAPHY.captionNumeric,
                          {
                            color:
                              rateBasis === 'monthly_net'
                                ? colors.textPrimary
                                : colors.textMuted,
                          },
                        ]}
                        maxFontSizeMultiplier={1.3}
                      >
                        Líquido % a.m.
                      </Text>
                    </Pressable>
                  </View>
                </View>

                <View style={[styles.hairline, { backgroundColor: colors.border }]} />

                <View style={styles.splitRow}>
                  <Pressable
                    onPress={() => ratePctRef.current?.focus()}
                    style={[styles.fieldRow, styles.flex]}
                    accessibilityRole="none"
                  >
                    <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                      {rateBasis === 'annual_gross' ? 'CDI bruto (% a.a.)' : 'Rend. líq. (% a.m.)'}
                    </Text>
                    <View style={styles.affixRow}>
                      <TextInput
                        ref={ratePctRef}
                        value={ratePct}
                        onChangeText={setRatePct}
                        keyboardType="decimal-pad"
                        returnKeyType="next"
                        submitBehavior="submit"
                        onSubmitEditing={() => cashbackPctRef.current?.focus()}
                        selectTextOnFocus
                        inputAccessoryViewID={
                          Platform.OS === 'ios' ? NUMPAD_ACCESSORY_ID : undefined
                        }
                        placeholder={rateBasis === 'annual_gross' ? '14,25' : '0,85'}
                        placeholderTextColor={colors.textMuted}
                        accessibilityLabel="Taxa de rendimento"
                        style={[
                          styles.inlineInput,
                          TYPOGRAPHY.numeric,
                          { color: colors.textPrimary },
                        ]}
                      />
                      <Text style={[TYPOGRAPHY.numeric, { color: colors.textMuted }]}>%</Text>
                    </View>
                    {companionRateHint ? (
                      <Text style={[TYPOGRAPHY.caption, { color: colors.textMuted }]}>
                        {companionRateHint}
                      </Text>
                    ) : null}
                  </Pressable>

                  <View style={[styles.verticalHairline, { backgroundColor: colors.border }]} />

                  <Pressable
                    onPress={() => cashbackPctRef.current?.focus()}
                    style={[styles.fieldRow, styles.flex]}
                    accessibilityRole="none"
                  >
                    <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                      Cashback
                    </Text>
                    <View style={styles.affixRow}>
                      <TextInput
                        ref={cashbackPctRef}
                        value={cashbackPct}
                        onChangeText={setCashbackPct}
                        keyboardType="decimal-pad"
                        returnKeyType="done"
                        onSubmitEditing={() => Keyboard.dismiss()}
                        selectTextOnFocus
                        inputAccessoryViewID={
                          Platform.OS === 'ios' ? NUMPAD_ACCESSORY_ID : undefined
                        }
                        placeholder="0,00"
                        placeholderTextColor={colors.textMuted}
                        accessibilityLabel="Percentual de cashback do cartão"
                        style={[
                          styles.inlineInput,
                          TYPOGRAPHY.numeric,
                          { color: colors.textPrimary },
                        ]}
                      />
                      <Text style={[TYPOGRAPHY.numeric, { color: colors.textMuted }]}>%</Text>
                    </View>
                  </Pressable>
                </View>

                <View style={[styles.hairline, { backgroundColor: colors.border }]} />

                <View style={styles.switchRow}>
                  <View style={styles.flex}>
                    <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}>
                      Descontar IR regressivo
                    </Text>
                    <Text style={[TYPOGRAPHY.caption, { color: colors.textMuted }]}>
                      {rateBasis === 'annual_gross'
                        ? 'Tabela Receita Federal (22,5% a 15%)'
                        : 'Indisponível no modo taxa líquida mensal'}
                    </Text>
                  </View>
                  <Switch
                    value={rateBasis === 'annual_gross' && applyIr}
                    disabled={rateBasis !== 'annual_gross'}
                    onValueChange={(next) => {
                      triggerSelectionHaptic();
                      setApplyIr(next);
                    }}
                    trackColor={{ false: colors.borderStrong, true: colors.accent }}
                    accessibilityLabel="Descontar imposto de renda regressivo"
                  />
                </View>
              </Animated.View>
            ) : null}
          </View>

          {/* 3. Signature Element: Live Verdict Band (IMMEDIATELY below inputs) */}
          <VerdictBand
            uiState={uiState}
            pixDiscountPctRaw={pixDiscountPct}
            onPressProjection={
              uiState.status === 'ready' ? () => router.push('/projection') : undefined
            }
          />
        </View>
      </ScrollView>

      {Platform.OS === 'ios' ? (
        <InputAccessoryView nativeID={NUMPAD_ACCESSORY_ID}>
          <View
            style={[
              styles.accessoryBar,
              { backgroundColor: colors.surfaceSubtle, borderTopColor: colors.border },
            ]}
          >
            <Pressable
              onPress={() => Keyboard.dismiss()}
              hitSlop={10}
              accessibilityRole="button"
              accessibilityLabel="Fechar teclado"
              style={styles.accessoryButton}
            >
              <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.accent }]}>OK</Text>
            </Pressable>
          </View>
        </InputAccessoryView>
      ) : null}
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  flex: {
    flex: 1,
  },
  headerAction: {
    minWidth: 44,
    minHeight: 44,
    alignItems: 'center',
    justifyContent: 'center',
  },
  scrollContent: {
    paddingHorizontal: SPACING.screen,
    paddingTop: SPACING.xs,
    alignItems: 'center',
  },
  container: {
    width: '100%',
    maxWidth: WEB_MAX_WIDTH,
    gap: SPACING.md,
  },
  sectionHeader: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: SPACING.xs,
    minHeight: 24,
  },
  clearButton: {
    paddingVertical: 4,
    paddingHorizontal: 4,
  },
  group: {
    borderRadius: RADIUS.md,
    borderWidth: 1,
    overflow: 'hidden',
  },
  fieldRow: {
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
    gap: 4,
  },
  affixRow: {
    flexDirection: 'row',
    alignItems: 'baseline',
    gap: 6,
  },
  heroInput: {
    flex: 1,
    fontSize: 26,
    lineHeight: 32,
    fontWeight: '700',
    letterSpacing: -0.5,
    fontVariant: ['tabular-nums'],
    paddingVertical: 2,
    ...(Platform.OS === 'android' ? { includeFontPadding: false } : {}),
  },
  inlineInput: {
    flex: 1,
    minHeight: 32,
    paddingVertical: 2,
  },
  splitRow: {
    flexDirection: 'row',
  },
  hairline: {
    height: HAIRLINE,
  },
  verticalHairline: {
    width: HAIRLINE,
  },
  quickChipsRow: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.sm,
    gap: SPACING.sm,
  },
  quickChip: {
    flex: 1,
    minHeight: 38,
    borderRadius: RADIUS.sm,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  drawerHeader: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
    minHeight: 56,
    gap: SPACING.md,
  },
  drawerSummary: {
    flex: 1,
    gap: 2,
  },
  drawerRight: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 4,
  },
  profileStrip: {
    gap: SPACING.sm,
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
  },
  profilePill: {
    minHeight: 44,
    paddingHorizontal: SPACING.lg,
    borderRadius: RADIUS.sm,
    borderWidth: 1,
    alignItems: 'center',
    justifyContent: 'center',
  },
  segmentedWrapper: {
    padding: SPACING.md,
  },
  segmentedTrack: {
    flexDirection: 'row',
    borderRadius: RADIUS.sm,
    padding: 3,
    gap: 4,
  },
  segmentedOption: {
    flex: 1,
    minHeight: 44,
    borderRadius: RADIUS.sm - 2,
    alignItems: 'center',
    justifyContent: 'center',
  },
  switchRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
    gap: SPACING.md,
    minHeight: 60,
  },
  accessoryBar: {
    flexDirection: 'row',
    justifyContent: 'flex-end',
    paddingHorizontal: SPACING.lg,
    borderTopWidth: HAIRLINE,
    minHeight: 44,
    alignItems: 'center',
  },
  accessoryButton: {
    minHeight: 44,
    minWidth: 44,
    alignItems: 'flex-end',
    justifyContent: 'center',
  },
});
