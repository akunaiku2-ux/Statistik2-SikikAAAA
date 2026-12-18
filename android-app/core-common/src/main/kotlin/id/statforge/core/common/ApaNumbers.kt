package id.statforge.core.common

import kotlin.math.abs

/**
 * Formatter angka gaya APA 7th (Charter B.4/B.5 Output Studio):
 * - p-value tanpa angka nol di depan, tiga desimal, "< .001" untuk nilai sangat kecil;
 * - statistik umum dua desimal (dapat dikonfigurasi);
 * - koefisien korelasi/beta tanpa nol di depan.
 * Nilai NaN/Infinity dari mesin dirender "—" dengan aman (angka mesin = JSON number/null, A.7.3).
 */
object ApaNumbers {

    const val MISSING = "—"

    fun decimal(value: Double?, places: Int = 2): String {
        if (value == null || value.isNaN() || value.isInfinite()) return MISSING
        return "%.${places}f".format(java.util.Locale.US, value)
    }

    /** p-value gaya APA: .023 / < .001 ; > .999 untuk nilai yang membulat ke 1.000 agar tidak keliru makna. */
    fun pValue(p: Double?): String {
        if (p == null || p.isNaN() || p.isInfinite()) return MISSING
        return when {
            p < 0.001 -> "< .001"
            p > 0.999 -> "> .999"
            else -> ".%03d".format(java.util.Locale.US, (p * 1000).let { it - (it % 1) }.toInt().coerceIn(0, 999))
        }
    }

    /** Korelasi/beta gaya APA tanpa nol di depan: .45 / −.32. */
    fun correlation(r: Double?, places: Int = 2): String {
        if (r == null || r.isNaN() || r.isInfinite()) return MISSING
        val formatted = "%.${places}f".format(java.util.Locale.US, abs(r)).removePrefix("0")
        return if (r < 0) "−$formatted" else formatted
    }

    /** Sel tabel generik sesuai `format` blok table (A.7.3): num|int|p|text. */
    fun cell(raw: String?, format: String, decimals: Int): String = when (format) {
        "p" -> raw?.toDoubleOrNull()?.let { pValue(it) } ?: raw ?: MISSING
        "num" -> raw?.toDoubleOrNull()?.let { decimal(it, decimals) } ?: raw ?: MISSING
        "int" -> raw?.toDoubleOrNull()?.let { it.toInt().toString() } ?: raw ?: MISSING
        else -> raw ?: MISSING
    }
}
