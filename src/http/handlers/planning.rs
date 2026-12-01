use booking_domain::{BookingRepository, BookingStatus, ResourceId, ResourceRepository, TimeSlot};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::{ToSpan, civil};
use serde::Serialize;

use crate::http::presenter;

/// Les heures affichees par le planning, de 8 h a 18 h (UTC).
const FIRST_HOUR: i8 = 8;
const LAST_HOUR: i8 = 18;

/// Les filtres du planning, lus dans la query string.
///
/// `#[laravel::query]` les rend INDULGENTS : une URL mise en favori avec un
/// `?resource=` qui n'existe plus, ou un `?week=abc`, retombe sur la valeur
/// par defaut au lieu de renvoyer une erreur. Sur une page qu'on partage,
/// c'est le bon comportement : il n'y a pas de formulaire precedent sur lequel
/// afficher le probleme.
#[laravel::query]
#[derive(Serialize)]
pub struct PlanningFilters {
    #[validate(uuid(4))]
    pub resource: Option<String>,
    #[default]
    #[validate(min_value(-52), max_value(52))]
    pub week: i32,
}

/// Une colonne du planning : un jour, et les heures deja prises.
///
/// La grille est calculee ICI, cote serveur, et non dans le navigateur comme
/// dans la version React/REST du POC. C'est le gain le plus concret du passage
/// a Inertia : le chevauchement entre un creneau et une case horaire suit la
/// MEME convention demi-ouverte que `TimeSlot::overlaps`, puisque c'est elle
/// qui repond. Aucune chance qu'une reimplementation en TypeScript derive.
#[derive(Debug, Serialize)]
struct DayView {
    date: String,
    taken_hours: Vec<i8>,
}

#[laravel::auth::page(home)]
pub async fn show(
    bookings: Inject<dyn BookingRepository>,
    resources: Inject<dyn ResourceRepository>,
    Query(filters): Query<PlanningFilters>,
) -> laravel::Result<Page> {
    let catalogue = resources.all().await?;
    let hours: Vec<i8> = (FIRST_HOUR..=LAST_HOUR).collect();

    let Some(selected) = filters
        .resource
        .as_deref()
        .and_then(|id| catalogue.iter().find(|resource| resource.id().as_str() == id))
        .or_else(|| catalogue.first())
    else {
        // Une base sans ressource : la page s'affiche vide plutot que de
        // casser. C'est l'etat normal avant `laravel db:seed`.
        return Ok(inertia::render(
            "Planning",
            props! {
                resources => Vec::<presenter::ResourceView>::new(),
                resource_id => "",
                week => filters.week,
                hours,
                days => Vec::<DayView>::new(),
            },
        ));
    };

    let resource_id = ResourceId::parse(selected.id().as_str())?;
    let week_start = monday_of_week(filters.week)?;

    let confirmed: Vec<TimeSlot> = bookings
        .overlapping(&resource_id, &week_window(week_start)?)
        .await?
        .into_iter()
        .filter(|booking| booking.status() == BookingStatus::Confirmed)
        .map(|booking| *booking.slot())
        .collect();

    let mut days = Vec::with_capacity(7);
    for offset in 0..7i64 {
        let date = week_start.checked_add(offset.days())?;

        days.push(DayView {
            date: date.to_string(),
            taken_hours: taken_hours(date, &confirmed)?,
        });
    }

    Ok(inertia::render(
        "Planning",
        props! {
            resources => presenter::resources(&catalogue),
            resource_id => selected.id().to_string(),
            week => filters.week,
            hours,
            days,
        },
    ))
}

/// Le lundi de la semaine demandee, en UTC.
///
/// Le domaine, la base et le planning travaillent tous en UTC : une
/// reservation de 9 h est a 9 h pour tout le monde. C'est un choix de POC
/// assume, et c'est le meme dans les trois autres versions.
fn monday_of_week(week: i32) -> laravel::Result<civil::Date> {
    let today = laravel::now().date();
    let offset = i64::from(today.weekday().to_monday_zero_offset());
    let monday = today.checked_sub(offset.days())?;

    Ok(monday.checked_add((i64::from(week) * 7).days())?)
}

fn week_window(week_start: civil::Date) -> laravel::Result<TimeSlot> {
    let start = at_utc(week_start, 0)?;
    let end = at_utc(week_start.checked_add(7.days())?, 0)?;

    Ok(TimeSlot::new(start, end)?)
}

fn taken_hours(date: civil::Date, confirmed: &[TimeSlot]) -> laravel::Result<Vec<i8>> {
    let mut taken = Vec::new();

    for hour in FIRST_HOUR..=LAST_HOUR {
        let cell = TimeSlot::new(at_utc(date, hour)?, at_utc(date, hour + 1)?)?;

        if confirmed.iter().any(|slot| slot.overlaps(&cell)) {
            taken.push(hour);
        }
    }

    Ok(taken)
}

fn at_utc(date: civil::Date, hour: i8) -> laravel::Result<booking_domain::Instant> {
    Ok(date.at(hour, 0, 0, 0).in_tz("UTC")?.timestamp())
}
