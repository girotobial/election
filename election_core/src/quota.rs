//! Functions that can provide a quota for the number of votes required to win a seat in an election

/// A function that provides the minimum votes required to win an election
pub type QuotaFn = fn(total_votes: u32, total_seats: u32) -> u32;

/// Determine the quota for using the Exact Droop method
///
/// <https://en.wikipedia.org/wiki/Droop_quota>
///
/// # Examples
///
/// ```
/// use election_core::quota::exact_droop;
/// let total_votes = 20;
/// let total_seats = 1;
/// let quota = exact_droop(total_votes, total_seats);
/// assert_eq!(quota, 11);
/// ```
pub const fn exact_droop(total_votes: u32, total_seats: u32) -> u32 {
    let denum = total_seats + 1;
    let div = total_votes.saturating_div(denum);
    div + 1
}

/// Determine the quota using the hare method
///
/// <https://en.wikipedia.org/wiki/Hare_quota>
/// # Examples
///
/// ```
/// use election_core::quota::hare;
/// let total_votes = 20;
/// let total_seats = 1;
/// let quota = hare(total_votes, total_seats);
/// assert_eq!(quota, 20);
/// ```
pub const fn hare(total_votes: u32, total_seats: u32) -> u32 {
    total_votes.saturating_div(total_seats)
}
