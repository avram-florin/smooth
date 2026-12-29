//! The categories of apps in Start, made from the ones in which Windows puts every app.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    Communication,
    Productivity,
    Creativity,
    Games,
    Entertainment,
    Reading,
    Development,
    Tools,
    #[default]
    Other,
}
impl Category {
    pub const ALL: [Category; 9] =
        [Category::Communication, Category::Productivity, Category::Creativity, Category::Games, Category::Entertainment, Category::Reading, Category::Development, Category::Tools, Category::Other];

    /// Windows has 31 categories, numbered from 1, too many for a glance; 0 is what it does not know.
    pub fn of(category: u32) -> Category {
        match category {
            // Communication (browsers too), social.
            2 | 8 => Category::Communication,
            // Productivity, personal finance, business.
            13 | 18 | 20 => Category::Productivity,
            // Photo and video, graphics, multimedia design, creativity.
            7 | 22 | 23 | 30 => Category::Creativity,
            3 => Category::Games,
            // Entertainment, music.
            16 | 17 => Category::Entertainment,
            // Travel, books, education, maps, government, news and weather, sports, information.
            4 | 14 | 19 | 21 | 24 | 25 | 26 | 31 => Category::Reading,
            15 => Category::Development,
            // Accessibility, security, personalization, utilities.
            1 | 5 | 6 | 9 => Category::Tools,
            _ => Category::Other,
        }
    }
}

/// Everything in its category, in the order it came. As in Windows, fewer than three are no category of their own, unless
/// it is one of `keep`.
pub fn sorted<T>(all: impl IntoIterator<Item = (Category, T)>, keep: impl Fn(Category) -> bool) -> Vec<(Category, Vec<T>)> {
    let mut out: Vec<(Category, Vec<(usize, T)>)> = Category::ALL.map(|g| (g, vec![])).into();
    for (i, (g, x)) in all.into_iter().enumerate() {
        out[g as usize].1.push((i, x));
    }
    let mut other = out.pop().map(|o| o.1).unwrap_or_default();
    for (_, v) in out.iter_mut().filter(|(g, v)| v.len() < 3 && !keep(*g)) {
        other.append(v);
    }
    other.sort_by_key(|(i, _)| *i);
    out.push((Category::Other, other));
    out.into_iter().filter(|(_, v)| !v.is_empty()).map(|(g, v)| (g, v.into_iter().map(|(_, x)| x).collect())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_categories_go_to_the_others() {
        let all = [(Category::Games, 'a'), (Category::Tools, 'b'), (Category::Other, 'c'), (Category::Games, 'd'), (Category::Tools, 'e'), (Category::Games, 'f')];
        assert_eq!(sorted(all, |_| false), [(Category::Games, vec!['a', 'd', 'f']), (Category::Other, vec!['b', 'c', 'e'])]);
        assert_eq!(sorted(all, |g| g == Category::Tools)[1..], [(Category::Tools, vec!['b', 'e']), (Category::Other, vec!['c'])]);
        assert_eq!(sorted::<char>([], |_| true), []);
    }
    #[test]
    fn every_category_is_at_its_place() {
        assert!(Category::ALL.iter().enumerate().all(|(i, g)| *g as usize == i));
        assert_eq!(
            [0, 2, 8, 9, 15, 22, 99].map(Category::of),
            [Category::Other, Category::Communication, Category::Communication, Category::Tools, Category::Development, Category::Creativity, Category::Other]
        );
    }
}
