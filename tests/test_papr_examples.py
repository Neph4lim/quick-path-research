import unittest

from quick_path.examples import (
    fixed_anchor_failure,
    large_window_only,
    local_shortcuts,
    multiscale_shortcut,
    overlapping_repairs,
)
from quick_path.papr import papr_epoch
from quick_path.shortest_path import dijkstra


class PaprExampleTests(unittest.TestCase):
    def test_local_shortcuts_width_2_fails_and_width_3_reaches_optimum(self) -> None:
        case = local_shortcuts()
        width_2 = papr_epoch(case.graph, case.greedy_path, [2])
        width_3 = papr_epoch(case.graph, case.greedy_path, [3])

        self.assertEqual(width_2.cost, 9)
        self.assertEqual(width_2.positive_repairs, 0)
        self.assertEqual(width_3.cost, 6)
        self.assertEqual(width_3.path, case.optimal_path)

    def test_large_window_only_requires_full_interval(self) -> None:
        case = large_window_only()
        small = papr_epoch(case.graph, case.greedy_path, [2, 3])
        full = papr_epoch(case.graph, case.greedy_path, [6])

        self.assertEqual(small.cost, 6)
        self.assertEqual(small.positive_repairs, 0)
        self.assertEqual(full.cost, 5)
        self.assertEqual(full.path, case.optimal_path)

    def test_multiscale_reaches_optimum_in_one_epoch(self) -> None:
        case = multiscale_shortcut()
        small = papr_epoch(case.graph, case.greedy_path, [3])
        multiscale = papr_epoch(case.graph, case.greedy_path, [3, 6])

        self.assertEqual(small.cost, 6)
        self.assertEqual(multiscale.cost, 4)
        self.assertEqual(multiscale.path, case.optimal_path)

    def test_fixed_anchor_failure_needs_full_interval(self) -> None:
        case = fixed_anchor_failure()
        anchored_left = dijkstra(case.graph, "s", "c")
        anchored_right = dijkstra(case.graph, "c", "t")
        full = papr_epoch(case.graph, case.greedy_path, [6])

        self.assertEqual(anchored_left.cost + anchored_right.cost, 6)
        self.assertEqual(full.cost, 4)
        self.assertEqual(full.path, case.optimal_path)

    def test_overlapping_repairs_selects_compatible_gain_not_raw_gain(self) -> None:
        case = overlapping_repairs()
        epoch = papr_epoch(case.graph, case.greedy_path, [3, 4, 5])

        self.assertEqual(epoch.raw_gain, 14)
        self.assertEqual(epoch.selected_gain, 3)
        self.assertEqual(epoch.cost, 4)


if __name__ == "__main__":
    unittest.main()
