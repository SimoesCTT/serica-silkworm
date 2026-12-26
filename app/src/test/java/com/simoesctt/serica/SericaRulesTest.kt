package com.simoesctt.serica
import org.junit.Assert.*
import org.junit.Test
class SericaRulesTest {
    @Test fun freeBatchLimit() {
        assertTrue(SericaRules.canAddBatch(0,false))
        assertFalse(SericaRules.canAddBatch(1,false))
        assertTrue(SericaRules.canAddBatch(9,true))
    }
    @Test fun stageNames() {
        assertEquals("Instar V", SericaRules.stageName(5))
        assertEquals("Spinning / mounting", SericaRules.stageName(6))
    }
}
