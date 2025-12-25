use serde::{Deserialize, Serialize, de::DeserializeOwned};

type TableRow = Option<Vec<String>>;

#[derive(Debug, Deserialize, Serialize)]
pub struct Statements {
    pub income_statement: Option<Statement<IncomeStatement>>,
    pub balance_sheet: Option<Statement<BalanceSheet>>,
    pub cash_flow_statement: Option<Statement<CashFlowStatement>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(bound(deserialize = "S: DeserializeOwned"))]
pub struct Statement<S: DeserializeOwned> {
    currency: String,
    data: S,
}

#[derive(Debug, Deserialize)]
pub struct NoStatement {
    #[serde(rename = "error")]
    pub _error: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IncomeStatement {
    #[serde(rename = "Period")]
    period: TableRow,
    #[serde(rename = "Period End Date")]
    period_end_date: TableRow,
    #[serde(rename = "Period Length")]
    period_length: TableRow,
    #[serde(rename = "Total Revenue")]
    total_revenue: TableRow,
    #[serde(rename = "Cost of Goods Sold Incl. D&A")]
    cost_of_goods_sold: TableRow,
    #[serde(rename = "Gross Profit")]
    gross_profit: TableRow,
    #[serde(rename = "Selling, General and Administrative Excl. Other")]
    selling: TableRow,
    #[serde(rename = "Research and Development")]
    research_and_development: TableRow,
    #[serde(rename = "Other Operating Expense")]
    other_operating_expense: TableRow,
    #[serde(rename = "Operating Income")]
    operating_income: TableRow,
    #[serde(rename = "Interest Expense")]
    interest_expense: TableRow,
    #[serde(rename = "Unusual Expense")]
    unusual_expense: TableRow,
    #[serde(rename = "Net Income Before Taxes")]
    net_income_before_taxes: TableRow,
    #[serde(rename = "Income Taxes")]
    income_taxes: TableRow,
    #[serde(rename = "Consolidated Net Income")]
    consolidated_net_income: TableRow,
    #[serde(rename = "Net Income From Continuing Operations")]
    net_income_from_continuing_operations: TableRow,
    #[serde(rename = "Net Income")]
    net_income: TableRow,
    #[serde(rename = "EPS (Recurring)")]
    eps_recurring: TableRow,
    #[serde(rename = "EPS (Basic, Before Extraordinaries)")]
    eps_basic: TableRow,
    #[serde(rename = "EPS (Diluted)")]
    eps_diluted: TableRow,
    #[serde(rename = "EBITDA")]
    ebitda: TableRow,
    #[serde(rename = "Non-Operating Income (Expense)")]
    non_operating_income: TableRow,
    #[serde(rename = "Other After Tax Adjustments")]
    other_after_tax_adjustments: TableRow,
    #[serde(rename = "Stock Option Compensation Expense")]
    stock_option_compensation_expense: TableRow,
    #[serde(rename = "Price To Earnings Ratio")]
    price_to_earnings_ratio: TableRow,
    #[serde(rename = "Price To Sales Ratio")]
    price_to_sales_ratio: TableRow,
    #[serde(rename = "Gross Margin")]
    gross_margin: TableRow,
    #[serde(rename = "Operating Margin")]
    operating_margin: TableRow,
    #[serde(rename = "Net Margin")]
    net_margin: TableRow,
    #[serde(rename = "Shares Outstanding")]
    shares_outstanding: TableRow,
    #[serde(rename = "Market Capitalization")]
    market_capitalization: TableRow,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct BalanceSheet {
    #[serde(rename = "Period")]
    period: TableRow,
    #[serde(rename = "Period End Date")]
    period_end_date: TableRow,
    #[serde(rename = "Cash & Short Term Investments")]
    cash_and_short_term_investments: TableRow,
    #[serde(rename = "Short Term Receivables")]
    short_term_receivables: TableRow,
    #[serde(rename = "Inventories")]
    inventories: TableRow,
    #[serde(rename = "Other Current Assets")]
    other_current_assets: TableRow,
    #[serde(rename = "Total Current Assets")]
    total_current_assets: TableRow,
    #[serde(rename = "Net Property, Plant & Equipment")]
    net_property_plant_equipment: TableRow,
    #[serde(rename = "Total Investments and Advances")]
    total_investments_and_advances: TableRow,
    #[serde(rename = "Long-Term Note Receivable")]
    long_term_note_receivable: TableRow,
    #[serde(rename = "Intangible Assets")]
    intangible_assets: TableRow,
    #[serde(rename = "Deferred Tax Assets")]
    deferred_tax_assets: TableRow,
    #[serde(rename = "Other Assets")]
    other_assets: TableRow,
    #[serde(rename = "Total Assets")]
    total_assets: TableRow,
    #[serde(rename = "Short Term Debt Incl. Current Port. of LT Debt")]
    short_term_debt: TableRow,
    #[serde(rename = "Accounts Payable")]
    accounts_payable: TableRow,
    #[serde(rename = "Income Tax Payable")]
    income_tax_payable: TableRow,
    #[serde(rename = "Other Current Liabilities")]
    other_current_liabilities: TableRow,
    #[serde(rename = "Total Current Liabilities")]
    total_current_liabilities: TableRow,
    #[serde(rename = "Long Term Debt")]
    long_term_debt: TableRow,
    #[serde(rename = "Provision for Risks Charges")]
    provision_for_risks_charges: TableRow,
    #[serde(rename = "Deferred Tax Liabilities")]
    deferred_tax_liabilities: TableRow,
    #[serde(rename = "Other Liabilities")]
    other_liabilities: TableRow,
    #[serde(rename = "Total Liabilities")]
    total_liabilities: TableRow,
    #[serde(rename = "Non-Equity Reserves")]
    non_equity_reserves: TableRow,
    #[serde(rename = "Preferred Stock - Carrying Value")]
    preferred_stock_carrying_value: TableRow,
    #[serde(rename = "Common Equity")]
    common_equity: TableRow,
    #[serde(rename = "Total Shareholders Equity")]
    total_shareholders_equity: TableRow,
    #[serde(rename = "Accumulated Minority Interest")]
    accumulated_minority_interest: TableRow,
    #[serde(rename = "Total Equity")]
    total_equity: TableRow,
    #[serde(rename = "Total Liabilities & Stockholders Equity")]
    total_liabilities_and_stockholders_equity: TableRow,
    #[serde(rename = "Book Value Per Share")]
    book_value_per_share: TableRow,
    #[serde(rename = "Tangible Book Value Per Share")]
    tangible_book_value_per_share: TableRow,
    #[serde(rename = "Full-Time Employees")]
    full_time_employees: TableRow,
    #[serde(rename = "Price to Book Ratio")]
    price_to_book_ratio: TableRow,
    #[serde(rename = "Return on Assets")]
    return_on_assets: TableRow,
    #[serde(rename = "Return on Equity")]
    return_on_equity: TableRow,
    #[serde(rename = "Return on Invested Capital")]
    return_on_invested_capital: TableRow,
    #[serde(rename = "Quick Ratio")]
    quick_ratio: TableRow,
    #[serde(rename = "Current Ratio")]
    current_ratio: TableRow,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CashFlowStatement {
    #[serde(rename = "Period")]
    period: TableRow,
    #[serde(rename = "Period End Date")]
    period_end_date: TableRow,
    #[serde(rename = "Period Length")]
    periodlength: TableRow,
    #[serde(rename = "Net Income")]
    net_income: TableRow,
    #[serde(rename = "Depreciation")]
    depreciation: TableRow,
    #[serde(rename = "Other Funds (Non Cash)")]
    other_funds_non_cash: TableRow,
    #[serde(rename = "Funds from Operations")]
    funds_from_operations: TableRow,
    #[serde(rename = "Extraordinary Item")]
    extraordinary_item: TableRow,
    #[serde(rename = "Changes in Working Capital")]
    changes_in_working_capital: TableRow,
    #[serde(rename = "Income Taxes Payable")]
    income_taxes_payable: TableRow,
    #[serde(rename = "Cash from Operating Activities")]
    cash_from_operating_activities: TableRow,
    #[serde(rename = "Capital Expenditures")]
    capital_expenditures: TableRow,
    #[serde(rename = "Net Assets From Acquisitions")]
    net_assets_from_acquisitions: TableRow,
    #[serde(rename = "Sale of Fixed Assets and Businesses")]
    sale_of_fixed_assets_and_businesses: TableRow,
    #[serde(rename = "Purchase or Sale of Investments")]
    purchase_or_sale_of_investments: TableRow,
    #[serde(rename = "Purchase of Investments")]
    purchase_of_investments: TableRow,
    #[serde(rename = "Sale Or Maturity of Investments")]
    sale_or_maturity_of_investments: TableRow,
    #[serde(rename = "Other Uses")]
    other_uses: TableRow,
    #[serde(rename = "Other Sources")]
    other_sources: TableRow,
    #[serde(rename = "Cash from Investing Activities")]
    cash_from_investing_activities: TableRow,
    #[serde(rename = "Cash Dividends Paid")]
    cash_dividend_paid: TableRow,
    #[serde(rename = "Change in Capital Stock")]
    change_in_capital_stock: TableRow,
    #[serde(rename = "Repurchase of Common Pref Stock")]
    repurchase_of_common_pref_stock: TableRow,
    #[serde(rename = "Sale of Common Pref Stock")]
    sale_of_common_pref_stock: TableRow,
    #[serde(rename = "Proceedsfrom Stock Options")]
    proceedsfrom_stock_options: TableRow,
    #[serde(rename = "Issuance or Reduction of Debt, Net")]
    issuance_or_reduction_of_debt_net: TableRow,
    #[serde(rename = "Change in Long Term Debt")]
    change_in_long_term_debt: TableRow,
    #[serde(rename = "Issuance of Long Term Debt")]
    issuance_of_long_term_debt: TableRow,
    #[serde(rename = "Reduction of Long Term Debt")]
    reduction_of_long_term_debt: TableRow,
    #[serde(rename = "Net Financing Active Other Cash Flow")]
    net_financing_active_other_cash_flow: TableRow,
    #[serde(rename = "Other Financing Activities Uses")]
    other_financing_activities_uses: TableRow,
    #[serde(rename = "Cash from Financing Activities")]
    cash_from_financing_activities: TableRow,
    #[serde(rename = "Exchange Rate Effect")]
    exchange_rate_effect: TableRow,
    #[serde(rename = "Net Change in Cash")]
    net_change_in_cash: TableRow,
    #[serde(rename = "Free Cash Flow")]
    free_cash_flow: TableRow,
    #[serde(rename = "Preferred Dividends (Cash Flow)")]
    preferred_dividends_cash_flow: TableRow,
    #[serde(rename = "Price to Free Cash Flow")]
    price_to_free_cash_flow: TableRow,
}
