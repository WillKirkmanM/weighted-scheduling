#[derive(Debug, Clone, Copy)]
pub struct Job {
    pub start: i32,
    pub finish: i32,
    pub weight: i32,
}

/// Calculates the maximum profit from non-overlapping jobs.
pub fn weighted_scheduling(mut jobs: Vec<Job>) -> i32 {
    if jobs.is_empty() {
        return 0;
    }

    // 1. Sort jobs strictly by finish time
    jobs.sort_unstable_by_key(|j| j.finish);

    let n = jobs.len();
    // dp[i] will store the maximum profit for jobs[0..=i]
    let mut dp = vec![0; n];
    dp[0] = jobs[0].weight;

    for i in 1..n {
        // Profit if we include the current job
        let mut incl_prof = jobs[i].weight;
        
        // 2. Binary search to find the latest job that doesn't overlap.
        // `partition_point` returns the index of the first element that DOES NOT 
        // satisfy the condition. Therefore, `l` is the number of jobs that finish 
        // before or exactly when the current job starts.
        let l = jobs[..i].partition_point(|j| j.finish <= jobs[i].start);
        
        if l > 0 {
            // Add the profit of the non-overlapping job found
            incl_prof += dp[l - 1];
        }
        
        // 3. Maximise between including or excluding the current job
        dp[i] = incl_prof.max(dp[i - 1]);
    }

    // The last element contains the maximum profit for the entire set
    dp[n - 1]
}

fn main() {
    let jobs = vec![
        Job { start: 3, finish: 10, weight: 20 },
        Job { start: 1, finish: 2, weight: 50 },
        Job { start: 6, finish: 19, weight: 100 },
        Job { start: 2, finish: 100, weight: 200 },
    ];

    let max_profit = weighted_scheduling(jobs);
    println!("The optimal profit is: {}", max_profit); // Expected output: 250
}