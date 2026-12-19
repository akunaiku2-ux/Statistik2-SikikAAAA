package id.statforge.common

import org.junit.Assert.assertEquals
import org.junit.Test

class ApaNumberFormatterTest {
    @Test
    fun statisticUsesDotDecimalAndFixedPrecisionIndependentOfDeviceLocale() {
        assertEquals("1,234.57", ApaNumberFormatter.statistic(1234.567, decimals = 2))
        assertEquals("-0.13", ApaNumberFormatter.statistic(-0.125, decimals = 2))
        assertEquals("0.00", ApaNumberFormatter.statistic(-0.0, decimals = 2))
    }

    @Test
    fun pValueUsesApaLeadingZeroAndSmallValueThreshold() {
        assertEquals("< .001", ApaNumberFormatter.pValue(0.0009))
        assertEquals(".001", ApaNumberFormatter.pValue(0.001))
        assertEquals(".120", ApaNumberFormatter.pValue(0.12))
        assertEquals("1.000", ApaNumberFormatter.pValue(1.0))
    }

    @Test(expected = IllegalArgumentException::class)
    fun pValueRejectsInvalidProbability() {
        ApaNumberFormatter.pValue(1.2)
    }

    @Test(expected = IllegalArgumentException::class)
    fun statisticRejectsNonFiniteInput() {
        ApaNumberFormatter.statistic(Double.NaN)
    }
}
