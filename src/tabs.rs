/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! An ordered list of tabs with one "active" (visible) tab.
//!
//! It is generic over the tab type `T` so that it can be unit-tested without
//! starting a web engine. In the browser, `T` is a Servo `WebView`.

pub struct TabList<T> {
    tabs: Vec<T>,
    active: usize,
}

impl<T: Clone + PartialEq> TabList<T> {
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.tabs.iter()
    }

    pub fn active(&self) -> Option<&T> {
        self.tabs.get(self.active)
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn index_of(&self, tab: &T) -> Option<usize> {
        self.tabs.iter().position(|t| t == tab)
    }

    /// Add a tab right after the active one and make it active.
    pub fn push_and_activate(&mut self, tab: T) {
        let index = if self.tabs.is_empty() {
            0
        } else {
            self.active + 1
        };
        self.tabs.insert(index, tab);
        self.active = index;
    }

    /// Make the tab at `index` active. Out-of-range indexes are ignored.
    pub fn activate(&mut self, index: usize) {
        if index < self.tabs.len() {
            self.active = index;
        }
    }

    /// Activate the next tab, wrapping around at the end.
    pub fn activate_next(&mut self) {
        if !self.tabs.is_empty() {
            self.active = (self.active + 1) % self.tabs.len();
        }
    }

    /// Activate the previous tab, wrapping around at the start.
    pub fn activate_previous(&mut self) {
        if !self.tabs.is_empty() {
            self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
        }
    }

    /// Remove the tab at `index` and return it. If it was active, the tab that
    /// takes its place (or the new last tab) becomes active.
    pub fn remove(&mut self, index: usize) -> Option<T> {
        if index >= self.tabs.len() {
            return None;
        }
        let removed = self.tabs.remove(index);
        if index < self.active || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1);
        }
        Some(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&'static str], active: usize) -> TabList<&'static str> {
        let mut tabs = TabList::new();
        for item in items {
            tabs.push_and_activate(*item);
        }
        tabs.activate(active);
        tabs
    }

    #[test]
    fn new_tabs_open_next_to_the_active_one() {
        let mut tabs = list(&["a", "b", "c"], 0);
        tabs.push_and_activate("new");
        assert_eq!(
            tabs.iter().copied().collect::<Vec<_>>(),
            ["a", "new", "b", "c"]
        );
        assert_eq!(tabs.active(), Some(&"new"));
    }

    #[test]
    fn closing_the_active_tab_activates_its_neighbour() {
        let mut tabs = list(&["a", "b", "c"], 1);
        assert_eq!(tabs.remove(1), Some("b"));
        assert_eq!(tabs.active(), Some(&"c"));

        let mut tabs = list(&["a", "b", "c"], 2);
        tabs.remove(2);
        assert_eq!(tabs.active(), Some(&"b"));
    }

    #[test]
    fn closing_a_tab_before_the_active_one_keeps_the_active_tab() {
        let mut tabs = list(&["a", "b", "c"], 2);
        tabs.remove(0);
        assert_eq!(tabs.active(), Some(&"c"));
    }

    #[test]
    fn closing_the_last_tab_leaves_an_empty_list() {
        let mut tabs = list(&["a"], 0);
        tabs.remove(0);
        assert!(tabs.is_empty());
        assert_eq!(tabs.active(), None);
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let mut tabs = list(&["a", "b", "c"], 2);
        tabs.activate_next();
        assert_eq!(tabs.active(), Some(&"a"));
        tabs.activate_previous();
        assert_eq!(tabs.active(), Some(&"c"));
    }
}
