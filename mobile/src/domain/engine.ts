import Decimal from 'decimal.js';

Decimal.set({
  precision: 28,
  rounding: Decimal.ROUND_HALF_UP,
});

export const MAX_TOTAL_VALUE = new Decimal(10_000_000);
export const MAX_INSTALLMENTS = 120;
export const MAX_MONTHLY_RATE_PCT = new Decimal(50);
export const MAX_ANNUAL_RATE_PCT = new Decimal(200);
export const MAX_CASHBACK_PCT = new Decimal(50);

export type TaxPolicy = 'none' | 'regressive_ir';
export type RateBasis = 'annual_gross' | 'monthly_net';
export type Verdict = 'card' | 'pix' | 'tie';

export interface CalculationInput {
  totalValue: Decimal;
  pixDiscountPct: Decimal;
  installments: number;
  rateBasis: RateBasis;
  ratePct: Decimal;
  cashbackPct: Decimal;
  taxPolicy: TaxPolicy;
}

export interface MonthSnapshot {
  month: number;
  startingBalance: Decimal;
  yieldEarned: Decimal;
  taxPaid: Decimal;
  installmentPaid: Decimal;
  cashbackEarned: Decimal;
  endingBalance: Decimal;
}

export interface CalculationResult {
  pixOutflow: Decimal;
  installmentValue: Decimal;
  totalCashback: Decimal;
  totalTaxPaid: Decimal;
  cardPresentValue: Decimal;
  presentValueAdvantage: Decimal;
  futureValueBalance: Decimal;
  breakEvenPixDiscountPct: Decimal;
  verdict: Verdict;
  monthlyLedger: MonthSnapshot[];
}

export type CalcOutcome =
  | { ok: true; value: CalculationResult }
  | { ok: false; error: string };

const ZERO = new Decimal(0);
const ONE = new Decimal(1);
const HUNDRED = new Decimal(100);
const TWELVE = new Decimal(12);

export function roundCurrency(value: Decimal): Decimal {
  return value.toDecimalPlaces(2, Decimal.ROUND_HALF_UP);
}

/**
 * Brazilian Receita Federal Regressive IR rate by elapsed month (30 days/month):
 * <= 180d (1..6): 22.5% | 181..360d (7..12): 20% | 361..720d (13..24): 17.5% | >720d: 15%
 */
export function regressiveIrRate(month: number): Decimal {
  if (month <= 6) return new Decimal('0.225');
  if (month <= 12) return new Decimal('0.200');
  if (month <= 24) return new Decimal('0.175');
  return new Decimal('0.150');
}

export function annualizedRatePct(monthlyRatePct: Decimal): Decimal | null {
  if (monthlyRatePct.lt(ZERO) || monthlyRatePct.gt(MAX_MONTHLY_RATE_PCT)) {
    return null;
  }
  const r = monthlyRatePct.div(HUNDRED);
  return ONE.plus(r).pow(12).minus(ONE).times(HUNDRED);
}

export function monthlyFromAnnualPct(annualRatePct: Decimal): Decimal | null {
  if (annualRatePct.lt(ZERO) || annualRatePct.gt(MAX_ANNUAL_RATE_PCT)) {
    return null;
  }
  if (annualRatePct.isZero()) {
    return ZERO;
  }
  const rAa = annualRatePct.div(HUNDRED);
  return ONE.plus(rAa).pow(ONE.div(TWELVE)).minus(ONE).times(HUNDRED);
}

export function calculate(input: CalculationInput): CalcOutcome {
  if (input.totalValue.lte(ZERO) || input.totalValue.gt(MAX_TOTAL_VALUE)) {
    return { ok: false, error: 'Valor total deve estar entre R$ 0,01 e R$ 10.000.000,00.' };
  }
  if (input.pixDiscountPct.lt(ZERO) || input.pixDiscountPct.gte(HUNDRED)) {
    return { ok: false, error: 'Desconto Pix deve estar entre 0% e 99,99%.' };
  }
  if (!Number.isInteger(input.installments) || input.installments < 1 || input.installments > MAX_INSTALLMENTS) {
    return { ok: false, error: 'Parcelas devem ser um numero inteiro entre 1 e 120.' };
  }
  if (input.cashbackPct.lt(ZERO) || input.cashbackPct.gt(MAX_CASHBACK_PCT)) {
    return { ok: false, error: 'Cashback deve estar entre 0% e 50%.' };
  }

  let monthlyRatePct: Decimal;
  if (input.rateBasis === 'annual_gross') {
    const converted = monthlyFromAnnualPct(input.ratePct);
    if (!converted) {
      return { ok: false, error: 'CDI anual deve estar entre 0% e 200%.' };
    }
    monthlyRatePct = converted;
  } else {
    if (input.ratePct.lt(ZERO) || input.ratePct.gt(MAX_MONTHLY_RATE_PCT)) {
      return { ok: false, error: 'Rendimento mensal deve estar entre 0% e 50%.' };
    }
    monthlyRatePct = input.ratePct;
  }

  const d = input.pixDiscountPct.div(HUNDRED);
  const r = monthlyRatePct.div(HUNDRED);
  const cb = input.cashbackPct.div(HUNDRED);

  const pixOutflow = input.totalValue.times(ONE.minus(d));
  const installmentValue = input.totalValue.div(input.installments);
  const totalCashback = input.totalValue.times(cb);
  const monthlyCashback = installmentValue.times(cb);
  const netInstallment = installmentValue.minus(monthlyCashback);

  let balance = pixOutflow;
  let discountFactor = ONE;
  let cardPresentValue = ZERO;
  let totalTaxPaid = ZERO;
  const monthlyLedger: MonthSnapshot[] = [];

  for (let month = 1; month <= input.installments; month += 1) {
    const startingBalance = balance;
    const grossYield = startingBalance.times(r);
    const irRate = input.taxPolicy === 'regressive_ir' ? regressiveIrRate(month) : ZERO;
    const taxPaid = grossYield.gt(ZERO) && !irRate.isZero() ? grossYield.times(irRate) : ZERO;
    const netYield = grossYield.minus(taxPaid);
    const endingBalance = startingBalance
      .plus(netYield)
      .minus(installmentValue)
      .plus(monthlyCashback);

    totalTaxPaid = totalTaxPaid.plus(taxPaid);
    monthlyLedger.push({
      month,
      startingBalance,
      yieldEarned: netYield,
      taxPaid,
      installmentPaid: installmentValue,
      cashbackEarned: monthlyCashback,
      endingBalance,
    });
    balance = endingBalance;

    const effectiveR = r.times(ONE.minus(irRate));
    discountFactor = discountFactor.times(ONE.plus(effectiveR));
    cardPresentValue = cardPresentValue.plus(netInstallment.div(discountFactor));
  }

  const presentValueAdvantage = pixOutflow.minus(cardPresentValue);
  const breakEvenPixDiscountPct = ONE.minus(cardPresentValue.div(input.totalValue)).times(HUNDRED);

  const roundedVp = roundCurrency(presentValueAdvantage);
  const verdict: Verdict = roundedVp.gt(ZERO) ? 'card' : roundedVp.lt(ZERO) ? 'pix' : 'tie';

  return {
    ok: true,
    value: {
      pixOutflow,
      installmentValue,
      totalCashback,
      totalTaxPaid,
      cardPresentValue,
      presentValueAdvantage,
      futureValueBalance: balance,
      breakEvenPixDiscountPct,
      verdict,
      monthlyLedger,
    },
  };
}

export function parsePtBrDecimal(raw: string): Decimal | null {
  const cleaned = raw.trim().replace(/R\$/gi, '').replace(/[%\s]/g, '');
  if (!cleaned) return null;

  const hasDot = cleaned.includes('.');
  const hasComma = cleaned.includes(',');
  let normalized = cleaned;

  if (hasDot && hasComma) {
    if (cleaned.lastIndexOf(',') > cleaned.lastIndexOf('.')) {
      normalized = cleaned.replace(/\./g, '').replace(',', '.');
    } else {
      normalized = cleaned.replace(/,/g, '');
    }
  } else if (hasComma) {
    if ((cleaned.match(/,/g) ?? []).length > 1) return null;
    normalized = cleaned.replace(',', '.');
  } else if ((cleaned.match(/\./g) ?? []).length > 1) {
    return null;
  }

  if (!/^\d+(\.\d+)?$/.test(normalized)) return null;
  try {
    return new Decimal(normalized);
  } catch {
    return null;
  }
}

export function formatPtBrNumber(value: Decimal): string {
  const rounded = roundCurrency(value);
  const isNeg = rounded.isNegative() && !rounded.isZero();
  const [intPart, fracPart = '00'] = rounded.abs().toFixed(2).split('.');
  const grouped = intPart.replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  return isNeg ? `-${grouped},${fracPart}` : `${grouped},${fracPart}`;
}

export function formatBrl(value: Decimal): string {
  const rounded = roundCurrency(value);
  if (rounded.isNegative() && !rounded.isZero()) {
    return `-R$ ${formatPtBrNumber(rounded.abs())}`;
  }
  return `R$ ${formatPtBrNumber(rounded.abs())}`;
}

export function formatSignedBrl(value: Decimal): string {
  const rounded = roundCurrency(value);
  if (rounded.gt(ZERO)) return `+ R$ ${formatPtBrNumber(rounded)}`;
  if (rounded.lt(ZERO)) return `- R$ ${formatPtBrNumber(rounded.abs())}`;
  return 'R$ 0,00';
}

export function formatPct(value: Decimal): string {
  return `${formatPtBrNumber(value)}%`;
}
