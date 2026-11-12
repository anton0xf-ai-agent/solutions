package ex.ex560;

import org.junit.jupiter.api.Disabled;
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

    @Test
    void empty() {
        assertEquals(0, solution.subarraySum(new int[]{}, 3));
    }

    @Test
    void oneFound() {
        assertEquals(1, solution.subarraySum(new int[]{3}, 3));
    }

    @Test
    void oneNotFound() {
        assertEquals(0, solution.subarraySum(new int[]{3}, 2));
    }

    @Test
    void twoFound() {
        assertEquals(1, solution.subarraySum(new int[]{1, 2}, 3));
    }

    @Test
    void threeAllFound() {
        assertEquals(1, solution.subarraySum(new int[]{1, 2, 3}, 6));
    }

    @Test
    void threeLast2Found() {
        assertEquals(1, solution.subarraySum(new int[]{1, 2, 3}, 5));
    }

    @Test
    void repetition() {
        assertEquals(2, solution.subarraySum(new int[]{0, 1, 2}, 3));
    }

    @Test
    void findZero() {
        assertEquals(0, solution.subarraySum(new int[]{1}, 0));
    }

}
