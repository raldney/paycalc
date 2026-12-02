import { describe, expect, test } from 'bun:test';
import Decimal from 'decimal.js';

import {
  annualizedRatePct,
  calculate,
  formatBrl,
  formatPct,
  formatSignedBrl,
  monthlyFromAnnualPct,
  parsePtBrDecimal,
  roundCurrency,
} from './engine';

describe('PayCalc Decimal Engine (exact parity with Rust v2.0)', () => {
  test('golden: card wins (1000, 2% Pix, 10x, 0.85% a.m., 1% CB)', () => {
    const out = calculate({
      totalValue: new Decimal(1000),
      pixDiscountPct: new Decimal(2),
      installments: 10,
      rateBasis: 'monthly_net',
      ratePct: new Decimal('0.85'),
      cashbackPct: new Decimal(1),
      taxPolicy: 'none',
    });
    expect(out.ok).toBe(true);
    if (!out.ok) return;
    expect(out.value.verdict).toBe('card');
    expect(roundCurrency(out.value.pixOutflow).toFixed(2)).toBe('980.00');
    expect(roundCurrency(out.value.totalCashback).toFixed(2)).toBe('10.00');
    expect(roundCurrency(out.value.presentValueAdvantage).toFixed(2)).toBe('34.75');
    expect(roundCurrency(out.value.futureValueBalance).toFixed(2)).toBe('37.82');
    expect(roundCurrency(out.value.breakEvenPixDiscountPct).toFixed(2)).toBe('5.48');
  });

  test('golden: pix wins (1000, 10% Pix, 3x, 0.85% a.m., 1% CB)', () => {
    const out = calculate({
      totalValue: new Decimal(1000),
      pixDiscountPct: new Decimal(10),
      installments: 3,
      rateBasis: 'monthly_net',
      ratePct: new Decimal('0.85'),
      cashbackPct: new Decimal(1),
      taxPolicy: 'none',
    });
    expect(out.ok).toBe(true);
    if (!out.ok) return;
    expect(out.value.verdict).toBe('pix');
    expect(roundCurrency(out.value.presentValueAdvantage).toFixed(2)).toBe('-73.41');
    expect(roundCurrency(out.value.futureValueBalance).toFixed(2)).toBe('-75.29');
    expect(roundCurrency(out.value.breakEvenPixDiscountPct).toFixed(2)).toBe('2.66');
  });

  test('golden: repeating installment 100/3', () => {
    const out = calculate({
      totalValue: new Decimal(100),
      pixDiscountPct: new Decimal(0),
      installments: 3,
      rateBasis: 'monthly_net',
      ratePct: new Decimal('0.85'),
      cashbackPct: new Decimal(0),
      taxPolicy: 'none',
    });
    expect(out.ok).toBe(true);
    if (!out.ok) return;
    expect(out.value.verdict).toBe('card');
    expect(roundCurrency(out.value.presentValueAdvantage).toFixed(2)).toBe('1.68');
    expect(roundCurrency(out.value.futureValueBalance).toFixed(2)).toBe('1.72');
  });

  test('golden: exact tie', () => {
    const out = calculate({
      totalValue: new Decimal(1000),
      pixDiscountPct: new Decimal(0),
      installments: 1,
      rateBasis: 'monthly_net',
      ratePct: new Decimal(0),
      cashbackPct: new Decimal(0),
      taxPolicy: 'none',
    });
    expect(out.ok).toBe(true);
    if (!out.ok) return;
    expect(out.value.verdict).toBe('tie');
  });

  test('V2.0 regressive IR flips borderline verdict (1000, 5% Pix, 10x, 14.25% a.a., 0% CB)', () => {
    const withIr = calculate({
      totalValue: new Decimal(1000),
      pixDiscountPct: new Decimal(5),
      installments: 10,
      rateBasis: 'annual_gross',
      ratePct: new Decimal('14.25'),
      cashbackPct: new Decimal(0),
      taxPolicy: 'regressive_ir',
    });
    const withoutIr = calculate({
      totalValue: new Decimal(1000),
      pixDiscountPct: new Decimal(5),
      installments: 10,
      rateBasis: 'annual_gross',
      ratePct: new Decimal('14.25'),
      cashbackPct: new Decimal(0),
      taxPolicy: 'none',
    });
    expect(withIr.ok && withoutIr.ok).toBe(true);
    if (!withIr.ok || !withoutIr.ok) return;

    expect(withIr.value.verdict).toBe('pix');
    expect(roundCurrency(withIr.value.totalTaxPaid).toFixed(2)).toBe('12.98');
    expect(roundCurrency(withIr.value.presentValueAdvantage).toFixed(2)).toBe('-3.76');

    expect(withoutIr.value.verdict).toBe('card');
    expect(roundCurrency(withoutIr.value.presentValueAdvantage).toFixed(2)).toBe('8.75');
  });

  test('annualized/monthly conversion and pt-BR parsing/formatting', () => {
    const monthly = monthlyFromAnnualPct(new Decimal('14.25'))!;
    expect(roundCurrency(monthly).toFixed(2)).toBe('1.12');
    expect(roundCurrency(annualizedRatePct(monthly)!).toFixed(2)).toBe('14.25');

    expect(parsePtBrDecimal('R$ 1.299,90')?.toFixed(2)).toBe('1299.90');
    expect(parsePtBrDecimal('14,25')?.toFixed(2)).toBe('14.25');
    expect(formatBrl(new Decimal('1234.56'))).toBe('R$ 1.234,56');
    expect(formatSignedBrl(new Decimal('-73.41'))).toBe('- R$ 73,41');
    expect(formatPct(new Decimal('5.48'))).toBe('5,48%');
  });
});
