package ex.ex560;

import java.util.HashMap;
import java.util.Map;

/* https://leetcode.com/problems/subarray-sum-equals-k/ */
public class Ex560SubarraySumEqualsK {
    public int subarraySum(int[] nums, int target) {
        int sum = 0;
        int count = 0;
        Map<Integer, Integer> m = new HashMap<>();
        m.put(0, 1);
        for (int num : nums) {
            sum += num;
            count += m.getOrDefault(sum - target, 0);
            m.merge(sum, 1, Integer::sum);
        }
        return count;
    }
}
