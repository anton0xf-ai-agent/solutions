package ex.ex437;

import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;

/* https://leetcode.com/problems/path-sum-iii/ */
public class Ex437PathSumIII {
    private Map<Long, Integer> m = new HashMap<>();

    public int pathSum(TreeNode root, int targetSum) {
        if (root == null) {
            return 0;
        }
        m.put(0L, 1);
        return dfs(root, 0, targetSum);
    }

    private int dfs(TreeNode node, long sum, long targetSum) {
        int count = 0;
        sum += node.val;
        count += m.getOrDefault(sum - targetSum, 0);
        m.merge(sum, 1, Integer::sum);
        if (node.left != null) {
            count += dfs(node.left, sum, targetSum);
        }
        if(node.right != null){
            count += dfs(node.right, sum, targetSum);
        }
        m.merge(sum, -1, Integer::sum);
        return count;
    }
}
