import React, { createContext, useCallback, useContext, useEffect, useMemo, useState } from 'react';
import AsyncStorage from '@react-native-async-storage/async-storage';
import Decimal from 'decimal.js';

import {
  annualizedRatePct,
  calculate,
  CalcOutcome,
  formatPct,
  formatPtBrNumber,
  monthlyFromAnnualPct,
  parsePtBrDecimal,
  RateBasis,
} from '../domain/engine';

export interface CardProfile {
  id: string;
  name: string;
  rateBasis: RateBasis;
  ratePct: string;
  applyIr: boolean;
  cashbackPct: string;
}

const STORAGE_KEY = '@paycalc/profiles_v1';

export const DEFAULT_PROFILES: CardProfile[] = [
  {
    id: 'cdb-xp',
    name: 'CDB 100% + 1%',
    rateBasis: 'annual_gross',
    ratePct: '14,25',
    applyIr: true,
    cashbackPct: '1,00',
  },
  {
    id: 'lci-isenta',
    name: 'LCI Isenta',
    rateBasis: 'annual_gross',
    ratePct: '12,00',
    applyIr: false,
    cashbackPct: '1,00',
  },
  {
    id: 'sem-cb',
    name: 'Sem Cashback',
    rateBasis: 'annual_gross',
    ratePct: '14,25',
    applyIr: true,
    cashbackPct: '0,00',
  },
];

export type CalculatorUiState =
  | { status: 'incomplete' }
  | { status: 'invalid'; error: string }
  | { status: 'ready'; outcome: Extract<CalcOutcome, { ok: true }>['value'] };

interface CalculatorContextValue {
  totalValue: string;
  pixDiscountPct: string;
  installments: string;
  rateBasis: RateBasis;
  ratePct: string;
  cashbackPct: string;
  applyIr: boolean;
  profiles: CardProfile[];
  activeProfileId: string | null;
  companionRateHint: string | null;
  uiState: CalculatorUiState;
  setTotalValue: (v: string) => void;
  setPixDiscountPct: (v: string) => void;
  setInstallments: (v: string) => void;
  setRatePct: (v: string) => void;
  setCashbackPct: (v: string) => void;
  setApplyIr: (v: boolean) => void;
  switchRateBasis: (basis: RateBasis) => void;
  selectProfile: (id: string) => void;
  addProfile: (profile: Omit<CardProfile, 'id'>) => void;
  deleteProfile: (id: string) => void;
  reset: () => void;
}

const CalculatorContext = createContext<CalculatorContextValue | null>(null);

export function CalculatorProvider({ children }: { children: React.ReactNode }) {
  const [totalValue, setTotalValue] = useState('1000,00');
  const [pixDiscountPct, setPixDiscountPct] = useState('5,00');
  const [installments, setInstallments] = useState('10');
  const [rateBasis, setRateBasis] = useState<RateBasis>('annual_gross');
  const [ratePct, setRatePct] = useState('14,25');
  const [cashbackPct, setCashbackPct] = useState('1,00');
  const [applyIr, setApplyIrState] = useState(true);
  const [profiles, setProfiles] = useState<CardProfile[]>(DEFAULT_PROFILES);
  const [activeProfileId, setActiveProfileId] = useState<string | null>(DEFAULT_PROFILES[0].id);

  useEffect(() => {
    let mounted = true;
    AsyncStorage.getItem(STORAGE_KEY)
      .then((raw) => {
        if (!mounted || !raw) return;
        const parsed = JSON.parse(raw) as CardProfile[];
        if (Array.isArray(parsed) && parsed.length > 0) {
          setProfiles(parsed);
        }
      })
      .catch(() => {
        // Fallback silently to default profiles
      });
    return () => {
      mounted = false;
    };
  }, []);

  const persistProfiles = useCallback((next: CardProfile[]) => {
    setProfiles(next);
    AsyncStorage.setItem(STORAGE_KEY, JSON.stringify(next)).catch(() => {});
  }, []);

  const handleSetRatePct = useCallback((v: string) => {
    setRatePct(v);
    setActiveProfileId(null);
  }, []);

  const handleSetCashbackPct = useCallback((v: string) => {
    setCashbackPct(v);
    setActiveProfileId(null);
  }, []);

  const setApplyIr = useCallback((v: boolean) => {
    setApplyIrState(v);
    setActiveProfileId(null);
  }, []);

  const switchRateBasis = useCallback(
    (nextBasis: RateBasis) => {
      if (nextBasis === rateBasis) return;
      const current = parsePtBrDecimal(ratePct);
      setRateBasis(nextBasis);
      setActiveProfileId(null);

      if (nextBasis === 'monthly_net') {
        setApplyIrState(false);
        if (current) {
          const converted = monthlyFromAnnualPct(current);
          if (converted) setRatePct(formatPtBrNumber(converted));
        }
      } else {
        setApplyIrState(true);
        if (current) {
          const converted = annualizedRatePct(current);
          if (converted) setRatePct(formatPtBrNumber(converted));
        }
      }
    },
    [rateBasis, ratePct],
  );

  const selectProfile = useCallback(
    (id: string) => {
      const target = profiles.find((p) => p.id === id);
      if (!target) return;
      setActiveProfileId(target.id);
      setRateBasis(target.rateBasis);
      setRatePct(target.ratePct);
      setApplyIrState(target.applyIr);
      setCashbackPct(target.cashbackPct);
    },
    [profiles],
  );

  const addProfile = useCallback(
    (draft: Omit<CardProfile, 'id'>) => {
      const created: CardProfile = {
        ...draft,
        id: `custom-${Date.now()}`,
      };
      persistProfiles([...profiles, created]);
      setActiveProfileId(created.id);
      setRateBasis(created.rateBasis);
      setRatePct(created.ratePct);
      setApplyIrState(created.applyIr);
      setCashbackPct(created.cashbackPct);
    },
    [persistProfiles, profiles],
  );

  const deleteProfile = useCallback(
    (id: string) => {
      const next = profiles.filter((p) => p.id !== id);
      persistProfiles(next);
      if (activeProfileId === id) {
        setActiveProfileId(null);
      }
    },
    [activeProfileId, persistProfiles, profiles],
  );

  const reset = useCallback(() => {
    setTotalValue('');
    setPixDiscountPct('');
    setInstallments('');
    const active = profiles.find((p) => p.id === activeProfileId) ?? DEFAULT_PROFILES[0];
    setRateBasis(active.rateBasis);
    setRatePct(active.ratePct);
    setApplyIrState(active.applyIr);
    setCashbackPct(active.cashbackPct);
  }, [activeProfileId, profiles]);

  const companionRateHint = useMemo(() => {
    const val = parsePtBrDecimal(ratePct);
    if (!val) return null;
    if (rateBasis === 'annual_gross') {
      const monthly = monthlyFromAnnualPct(val);
      return monthly ? `Equivale a ${formatPct(monthly)} a.m. bruto` : null;
    }
    const annual = annualizedRatePct(val);
    return annual ? `Equivale a ${formatPct(annual)} a.a. líquido` : null;
  }, [rateBasis, ratePct]);

  const uiState = useMemo<CalculatorUiState>(() => {
    if (!totalValue.trim() || !installments.trim() || !ratePct.trim()) {
      return { status: 'incomplete' };
    }

    const totalDec = parsePtBrDecimal(totalValue);
    if (!totalDec) return { status: 'invalid', error: 'Informe um valor total válido.' };

    // Treat empty Pix discount or cashback as 0% so checkout with no discount calculates immediately
    const pixDec = pixDiscountPct.trim() ? parsePtBrDecimal(pixDiscountPct) : new Decimal(0);
    if (!pixDec) return { status: 'invalid', error: 'Informe um desconto Pix válido.' };

    const nParsed = Number.parseInt(installments.trim(), 10);
    if (!Number.isFinite(nParsed) || String(nParsed) !== installments.trim()) {
      return { status: 'invalid', error: 'Parcelas devem ser um número inteiro entre 1 e 120.' };
    }

    const rateDec = parsePtBrDecimal(ratePct);
    if (!rateDec) return { status: 'invalid', error: 'Informe uma taxa de rendimento válida.' };

    const cbDec = cashbackPct.trim() ? parsePtBrDecimal(cashbackPct) : new Decimal(0);
    if (!cbDec) return { status: 'invalid', error: 'Informe um percentual de cashback válido.' };

    const taxPolicy = rateBasis === 'annual_gross' && applyIr ? 'regressive_ir' : 'none';
    const outcome = calculate({
      totalValue: totalDec,
      pixDiscountPct: pixDec,
      installments: nParsed,
      rateBasis,
      ratePct: rateDec,
      cashbackPct: cbDec,
      taxPolicy,
    });

    if (!outcome.ok) {
      return { status: 'invalid', error: outcome.error };
    }
    return { status: 'ready', outcome: outcome.value };
  }, [applyIr, cashbackPct, installments, pixDiscountPct, rateBasis, ratePct, totalValue]);

  const value = useMemo<CalculatorContextValue>(
    () => ({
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
      setRatePct: handleSetRatePct,
      setCashbackPct: handleSetCashbackPct,
      setApplyIr,
      switchRateBasis,
      selectProfile,
      addProfile,
      deleteProfile,
      reset,
    }),
    [
      activeProfileId,
      addProfile,
      applyIr,
      cashbackPct,
      companionRateHint,
      deleteProfile,
      handleSetCashbackPct,
      handleSetRatePct,
      installments,
      pixDiscountPct,
      profiles,
      rateBasis,
      ratePct,
      reset,
      selectProfile,
      setApplyIr,
      switchRateBasis,
      totalValue,
      uiState,
    ],
  );

  return <CalculatorContext.Provider value={value}>{children}</CalculatorContext.Provider>;
}

export function useCalculator(): CalculatorContextValue {
  const ctx = useContext(CalculatorContext);
  if (!ctx) {
    throw new Error('useCalculator must be used inside CalculatorProvider');
  }
  return ctx;
}
