import React, { useLayoutEffect, useRef, useState } from 'react';
import {
  Alert,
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
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { ScalePressable } from '../src/components/ScalePressable';
import { parsePtBrDecimal } from '../src/domain/engine';
import { CardProfile, useCalculator } from '../src/state/CalculatorContext';
import {
  HAIRLINE,
  RADIUS,
  SPACING,
  TYPOGRAPHY,
  WEB_MAX_WIDTH,
} from '../src/theme/tokens';
import { useTheme } from '../src/theme/useTheme';

export default function ProfilesModalScreen() {
  const { colors } = useTheme();
  const insets = useSafeAreaInsets();
  const navigation = useNavigation();
  const {
    profiles,
    activeProfileId,
    rateBasis: currentBasis,
    ratePct: currentRate,
    cashbackPct: currentCashback,
    applyIr: currentApplyIr,
    selectProfile,
    addProfile,
    deleteProfile,
  } = useCalculator();

  // Pre-fill new profile from current calculator settings so saving a tweaked config takes 1 field
  const [name, setName] = useState('');
  const [ratePct, setRatePct] = useState(currentRate || '14,25');
  const [cashbackPct, setCashbackPct] = useState(currentCashback || '1,00');
  const [applyIr, setApplyIr] = useState(currentBasis === 'annual_gross' ? currentApplyIr : false);
  const [formError, setFormError] = useState<string | null>(null);

  const nameRef = useRef<React.ComponentRef<typeof TextInput>>(null);
  const rateRef = useRef<React.ComponentRef<typeof TextInput>>(null);
  const cashbackRef = useRef<React.ComponentRef<typeof TextInput>>(null);

  useLayoutEffect(() => {
    navigation.setOptions({
      headerRight: () => (
        <Pressable
          onPress={() => router.back()}
          hitSlop={10}
          accessibilityRole="button"
          accessibilityLabel="Fechar perfis"
          style={styles.closeButton}
        >
          <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.accent }]} maxFontSizeMultiplier={1.3}>
            Fechar
          </Text>
        </Pressable>
      ),
    });
  }, [colors.accent, navigation]);

  function handleSave() {
    const trimmed = name.trim();
    if (!trimmed) {
      setFormError('Informe um nome para o perfil.');
      nameRef.current?.focus();
      return;
    }
    const maxRate = currentBasis === 'annual_gross' ? 200 : 50;
    const parsedRate = parsePtBrDecimal(ratePct);
    if (!parsedRate || parsedRate.lt(0) || parsedRate.gt(maxRate)) {
      setFormError(
        currentBasis === 'annual_gross'
          ? 'CDI anual deve estar entre 0% e 200%.'
          : 'Rendimento mensal deve estar entre 0% e 50%.',
      );
      return;
    }
    const parsedCb = parsePtBrDecimal(cashbackPct);
    if (!parsedCb || parsedCb.lt(0) || parsedCb.gt(50)) {
      setFormError('Cashback deve estar entre 0% e 50%.');
      return;
    }

    setFormError(null);
    Keyboard.dismiss();
    if (Platform.OS !== 'web') {
      Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light).catch(() => {});
    }
    addProfile({
      name: trimmed,
      rateBasis: currentBasis,
      ratePct: ratePct.trim(),
      applyIr: currentBasis === 'annual_gross' ? applyIr : false,
      cashbackPct: cashbackPct.trim(),
    });
    setName('');
    router.back();
  }

  function confirmDelete(profile: CardProfile) {
    Alert.alert(
      'Remover perfil',
      `Deseja remover "${profile.name}"?`,
      [
        { text: 'Cancelar', style: 'cancel' },
        {
          text: 'Remover',
          style: 'destructive',
          onPress: () => deleteProfile(profile.id),
        },
      ],
    );
  }

  return (
    <KeyboardAvoidingView
      style={[styles.flex, { backgroundColor: colors.background }]}
      behavior={Platform.OS === 'ios' ? 'padding' : undefined}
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
          <Text style={[TYPOGRAPHY.section, { color: colors.textMuted }]}>
            Perfis salvos
          </Text>

          <View
            style={[
              styles.group,
              { backgroundColor: colors.surface, borderColor: colors.border },
            ]}
          >
            {profiles.map((profile, idx) => {
              const selected = profile.id === activeProfileId;
              return (
                <View key={profile.id}>
                  {idx > 0 ? (
                    <View style={[styles.hairline, { backgroundColor: colors.border }]} />
                  ) : null}
                  <View style={styles.profileRow}>
                    <Pressable
                      onPress={() => {
                        if (Platform.OS !== 'web') {
                          Haptics.selectionAsync().catch(() => {});
                        }
                        selectProfile(profile.id);
                        router.back();
                      }}
                      accessibilityRole="button"
                      accessibilityLabel={`Selecionar perfil ${profile.name}`}
                      style={styles.profileSelectArea}
                    >
                      <Feather
                        name={selected ? 'check-circle' : 'circle'}
                        size={18}
                        color={selected ? colors.accent : colors.textMuted}
                      />
                      <View style={styles.flex}>
                        <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}>
                          {profile.name}
                        </Text>
                        <Text style={[TYPOGRAPHY.captionNumeric, { color: colors.textMuted }]}>
                          {profile.ratePct}% {profile.rateBasis === 'annual_gross' ? 'a.a.' : 'a.m.'} {'\u00B7'}{' '}
                          {profile.applyIr ? 'Com IR' : 'Isento'} {'\u00B7'} CB {profile.cashbackPct}%
                        </Text>
                      </View>
                    </Pressable>

                    {profiles.length > 1 ? (
                      <Pressable
                        onPress={() => confirmDelete(profile)}
                        hitSlop={10}
                        accessibilityRole="button"
                        accessibilityLabel={`Remover perfil ${profile.name}`}
                        style={styles.deleteButton}
                      >
                        <Feather name="trash-2" size={17} color={colors.textMuted} />
                      </Pressable>
                    ) : null}
                  </View>
                </View>
              );
            })}
          </View>

          <Text style={[TYPOGRAPHY.section, { color: colors.textMuted, marginTop: SPACING.md }]}>
            Salvar configuração como perfil
          </Text>

          <View
            style={[
              styles.group,
              { backgroundColor: colors.surface, borderColor: colors.border },
            ]}
          >
            <Pressable
              onPress={() => nameRef.current?.focus()}
              style={styles.fieldRow}
              accessibilityRole="none"
            >
              <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                Nome do perfil
              </Text>
              <TextInput
                ref={nameRef}
                value={name}
                onChangeText={setName}
                placeholder="Ex.: Cartão Black 1,5%"
                placeholderTextColor={colors.textMuted}
                autoComplete="off"
                returnKeyType="next"
                submitBehavior="submit"
                onSubmitEditing={() => rateRef.current?.focus()}
                accessibilityLabel="Nome do novo perfil"
                style={[styles.input, TYPOGRAPHY.body, { color: colors.textPrimary }]}
              />
            </Pressable>

            <View style={[styles.hairline, { backgroundColor: colors.border }]} />

            <View style={styles.splitRow}>
              <Pressable
                onPress={() => rateRef.current?.focus()}
                style={[styles.fieldRow, styles.flex]}
                accessibilityRole="none"
              >
                <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                  {currentBasis === 'annual_gross' ? 'CDI bruto (% a.a.)' : 'Rend. líq. (% a.m.)'}
                </Text>
                <TextInput
                  ref={rateRef}
                  value={ratePct}
                  onChangeText={setRatePct}
                  keyboardType="decimal-pad"
                  returnKeyType="next"
                  submitBehavior="submit"
                  onSubmitEditing={() => cashbackRef.current?.focus()}
                  selectTextOnFocus
                  accessibilityLabel="Taxa de rendimento do perfil"
                  style={[styles.input, TYPOGRAPHY.numeric, { color: colors.textPrimary }]}
                />
              </Pressable>
              <View style={[styles.verticalHairline, { backgroundColor: colors.border }]} />
              <Pressable
                onPress={() => cashbackRef.current?.focus()}
                style={[styles.fieldRow, styles.flex]}
                accessibilityRole="none"
              >
                <Text style={[TYPOGRAPHY.caption, { color: colors.textSecondary }]}>
                  Cashback (%)
                </Text>
                <TextInput
                  ref={cashbackRef}
                  value={cashbackPct}
                  onChangeText={setCashbackPct}
                  keyboardType="decimal-pad"
                  returnKeyType="done"
                  onSubmitEditing={handleSave}
                  selectTextOnFocus
                  accessibilityLabel="Cashback do perfil"
                  style={[styles.input, TYPOGRAPHY.numeric, { color: colors.textPrimary }]}
                />
              </Pressable>
            </View>

            {currentBasis === 'annual_gross' ? (
              <>
                <View style={[styles.hairline, { backgroundColor: colors.border }]} />
                <View style={styles.switchRow}>
                  <Text style={[TYPOGRAPHY.bodyStrong, { color: colors.textPrimary }]}>
                    Descontar IR regressivo
                  </Text>
                  <Switch
                    value={applyIr}
                    onValueChange={setApplyIr}
                    trackColor={{ false: colors.borderStrong, true: colors.accent }}
                    accessibilityLabel="Aplicar IR regressivo neste perfil"
                  />
                </View>
              </>
            ) : null}
          </View>

          {formError ? (
            <Text style={[TYPOGRAPHY.caption, { color: colors.danger }]}>
              {formError}
            </Text>
          ) : null}

          <ScalePressable
            onPress={handleSave}
            accessibilityLabel="Salvar novo perfil"
            style={[styles.saveButton, { backgroundColor: colors.accent }]}
          >
            <Text
              style={[TYPOGRAPHY.bodyStrong, { color: colors.accentText }]}
              maxFontSizeMultiplier={1.3}
            >
              Salvar perfil
            </Text>
          </ScalePressable>
        </View>
      </ScrollView>
    </KeyboardAvoidingView>
  );
}

const styles = StyleSheet.create({
  flex: {
    flex: 1,
  },
  closeButton: {
    minHeight: 44,
    minWidth: 44,
    alignItems: 'flex-end',
    justifyContent: 'center',
  },
  scrollContent: {
    paddingHorizontal: SPACING.screen,
    paddingTop: SPACING.md,
    alignItems: 'center',
  },
  container: {
    width: '100%',
    maxWidth: WEB_MAX_WIDTH,
    gap: SPACING.md,
  },
  group: {
    borderRadius: RADIUS.md,
    borderWidth: 1,
    overflow: 'hidden',
  },
  profileRow: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingHorizontal: SPACING.lg,
    minHeight: 60,
  },
  profileSelectArea: {
    flex: 1,
    flexDirection: 'row',
    alignItems: 'center',
    gap: SPACING.md,
    paddingVertical: SPACING.md,
  },
  deleteButton: {
    minWidth: 44,
    minHeight: 44,
    alignItems: 'flex-end',
    justifyContent: 'center',
  },
  fieldRow: {
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
    gap: SPACING.xs,
  },
  input: {
    minHeight: 36,
    paddingVertical: 4,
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
  switchRow: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'space-between',
    paddingHorizontal: SPACING.lg,
    paddingVertical: SPACING.md,
    minHeight: 56,
  },
  saveButton: {
    minHeight: 50,
    borderRadius: RADIUS.md,
    alignItems: 'center',
    justifyContent: 'center',
  },
});
