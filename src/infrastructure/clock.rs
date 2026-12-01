use booking_domain::{Clock, Instant};

/// L'horloge reelle, branchee sur celle du framework.
///
/// Elle appelle `laravel::now()` et non l'horloge systeme, et ca a une
/// consequence precieuse : `app.travel(25.hours())` dans un test HTTP deplace
/// aussi le temps que voit le DOMAINE. On garde donc la purete du port `Clock`
/// (le domaine ne connait pas Laravel) sans perdre le voyage dans le temps du
/// framework. Les tests de use cases, eux, injectent `FixedClock`.
pub struct FrameworkClock;

impl Clock for FrameworkClock {
    fn now(&self) -> Instant {
        laravel::now().timestamp()
    }
}
