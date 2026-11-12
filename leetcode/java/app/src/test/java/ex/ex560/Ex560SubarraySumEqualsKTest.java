package ex.ex560;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class Ex560SubarraySumEqualsKTest {
    private Ex560SubarraySumEqualsK solution = new Ex560SubarraySumEqualsK();

    @Test
    @DisplayName("nums = [1,1,1], k = 2")
    void example1() {
        assertEquals(2, solution.subarraySum(new int[]{1, 1, 1}, 2));
    }

    @Test
    @DisplayName("nums = [1,2,3], k = 3")
    void example2() {
        assertEquals(2, solution.subarraySum(new int[]{1, 2, 3}, 3));
    }
}
