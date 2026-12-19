package id.statforge.common

import java.math.RoundingMode
import java.text.DecimalFormat
import java.text.DecimalFormatSymbols
import java.util.Locale

/** APA-style numeric rendering with US decimal punctuation and deterministic thousands grouping. */
object ApaNumberFormatter {
    /** Formats descriptive statistics with a leading zero and fixed precision. */
    fun statistic(value: Double, decimals: Int = 2): String =
        formatFinite(value, decimals, pattern = "#,##0")

    /**
     * Formats a probability without a leading zero; values below .001 use APA's threshold form.
     * Non-finite and out-of-range values are rejected instead of silently rendered as statistics.
     */
    fun pValue(value: Double): String {
        require(value.isFinite() && value in 0.0..1.0) { "p must be a finite value between 0 and 1" }
        return if (value < 0.001) "< .001" else formatFinite(value, decimals = 3, pattern = "#")
    }

    private fun formatFinite(value: Double, decimals: Int, pattern: String): String {
        require(value.isFinite()) { "statistic must be finite" }
        require(decimals in 0..10) { "decimals must be between 0 and 10" }
        val decimalPattern = if (decimals == 0) pattern else "$pattern.${"0".repeat(decimals)}"
        val formatter = DecimalFormat(decimalPattern, DecimalFormatSymbols.getInstance(Locale.US)).apply {
            roundingMode = RoundingMode.HALF_UP
            isGroupingUsed = pattern.contains(',')
            minimumFractionDigits = decimals
            maximumFractionDigits = decimals
        }
        return formatter.format(if (value == 0.0) 0.0 else value)
    }
}
