#[cfg(test)]
mod tests {
    use super::super::*;

    #[test]
    fn axes_indexes_and_counts_are_nominal() {
        let address = CellAddr::new(ColumnIndex::from_host(3), RowIndex::from_host(7));
        assert_eq!(address.column(), ColumnIndex::from_host(3));
        assert_eq!(address.row(), RowIndex::from_host(7));
        assert_ne!(
            std::any::TypeId::of::<ColumnIndex>(),
            std::any::TypeId::of::<RowIndex>()
        );
        assert_ne!(
            std::any::TypeId::of::<ColumnCount>(),
            std::any::TypeId::of::<ColumnIndex>()
        );
    }

    #[test]
    fn external_and_renderer_conversions_are_checked() {
        assert_eq!(ColumnIndex::try_from(7_u64), Ok(ColumnIndex::from_host(7)));
        assert_eq!(RowIndex::from_host(65_535).to_renderer_u16(), Ok(u16::MAX));
        assert!(matches!(
            RowIndex::from_host(65_536).to_renderer_u16(),
            Err(CoordinateError::RendererOverflow)
        ));
        if usize::BITS < u64::BITS {
            assert!(ColumnIndex::try_from(u64::MAX).is_err());
        }
    }

    #[test]
    fn a1_supports_arbitrary_columns_and_typed_errors() {
        for (text, column, row) in [
            ("A1", 0, 0),
            ("Z1", 25, 0),
            ("AA1", 26, 0),
            ("ZZ9", 701, 8),
            ("AAA42", 702, 41),
            ("FXSHRXW1", 2_147_483_646, 0),
        ] {
            let address: CellAddr = text.parse().expect("valid A1");
            assert_eq!(address, CellAddr::from_host(column, row));
            assert_eq!(address.to_string(), text);
        }
        assert_eq!("".parse::<CellAddr>(), Err(A1ParseError::Empty));
        assert_eq!("1".parse::<CellAddr>(), Err(A1ParseError::MissingColumn));
        assert_eq!("A".parse::<CellAddr>(), Err(A1ParseError::MissingRow));
        assert_eq!("A0".parse::<CellAddr>(), Err(A1ParseError::ZeroRow));
        assert_eq!(
            "A1x".parse::<CellAddr>(),
            Err(A1ParseError::InvalidCharacter)
        );
        assert_eq!(
            "ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ1".parse::<CellAddr>(),
            Err(A1ParseError::Overflow),
        );
    }

    #[test]
    fn ranges_normalize_and_iterate_row_major() {
        let range = CellRange::new(CellAddr::from_host(2, 1), CellAddr::from_host(0, 0));
        assert_eq!(range.start(), CellAddr::from_host(0, 0));
        assert_eq!(range.end(), CellAddr::from_host(2, 1));
        assert_eq!(
            range.into_iter().collect::<Vec<_>>(),
            vec![
                CellAddr::from_host(0, 0),
                CellAddr::from_host(1, 0),
                CellAddr::from_host(2, 0),
                CellAddr::from_host(0, 1),
                CellAddr::from_host(1, 1),
                CellAddr::from_host(2, 1),
            ],
        );
    }

    #[test]
    fn range_iteration_handles_representational_edges() {
        let maximum = CellAddr::from_host(usize::MAX, usize::MAX);
        assert_eq!(maximum.to_string().parse::<CellAddr>(), Ok(maximum));
        assert_eq!(
            CellRange::new(maximum, maximum)
                .into_iter()
                .collect::<Vec<_>>(),
            vec![maximum]
        );
        assert!(CellRange::from_ordered(maximum, CellAddr::from_host(0, 0)).is_none());
    }
}
