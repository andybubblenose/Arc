#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepGProp.hxx>
#include <BRepLib_ToolTriangulatedShape.hxx>
#include <BRep_Tool.hxx>
#include <GProp_GProps.hxx>
#include <Geom_BSplineSurface.hxx>
#include <GCPnts_QuasiUniformDeflection.hxx>
#include <HLRAlgo_EdgeIterator.hxx>
#include <HLRAlgo_EdgeStatus.hxx>
#include <HLRAlgo_Projector.hxx>
#include <HLRBRep_PolyAlgo.hxx>
#include <Poly_Triangulation.hxx>
#include <Standard_Failure.hxx>
#include <Standard_Version.hxx>
#include <TColStd_Array1OfInteger.hxx>
#include <TColStd_Array1OfReal.hxx>
#include <TColStd_Array2OfReal.hxx>
#include <TColgp_Array2OfPnt.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopTools_IndexedMapOfShape.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Shape.hxx>
#include <gp_Ax2.hxx>
#include <gp_Dir.hxx>
#include <gp_Vec.hxx>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <memory>
#include <stdexcept>
#include <vector>

struct ArcPoint { double x, y, z; };
struct ArcShape {
    TopoDS_Shape shape; // Authoritative exact OCCT shape, retained for the handle lifetime.
    std::vector<ArcPoint> triangles;
    // Nodal surface normals parallel to triangles; face boundaries remain split.
    std::vector<ArcPoint> triangle_normals;
    // Consecutive pairs sampled from topological edges, never tessellation diagonals.
    std::vector<ArcPoint> edge_lines;
    std::vector<ArcPoint> vertices;
};
struct ArcLineSet { std::vector<ArcPoint> points; };
static thread_local char last_error[1024] = {};
static void error(const char* message) noexcept {
    std::snprintf(last_error, sizeof(last_error), "%s", message ? message : "Unknown geometry error");
}
static ArcPoint point(const gp_Pnt& p) { return {p.X(), p.Y(), p.Z()}; }

static ArcShape* finish(TopoDS_Shape shape) {
    if (!BRepCheck_Analyzer(shape).IsValid()) throw std::runtime_error("OCCT produced an invalid shape");
    auto result = std::make_unique<ArcShape>();
    result->shape = std::move(shape);
    BRepMesh_IncrementalMesh mesh(result->shape, 0.001, false, 0.15, false);
    if (!mesh.IsDone()) throw std::runtime_error("OCCT tessellation failed");
    for (TopExp_Explorer it(result->shape, TopAbs_FACE); it.More(); it.Next()) {
        const auto face = TopoDS::Face(it.Current());
        TopLoc_Location location;
        const auto triangulation = BRep_Tool::Triangulation(face, location);
        if (triangulation.IsNull()) throw std::runtime_error("Missing face triangulation");
        BRepLib_ToolTriangulatedShape::ComputeNormals(face, triangulation);
        for (int i = 1; i <= triangulation->NbTriangles(); ++i) {
            int a, b, c;
            triangulation->Triangle(i).Get(a, b, c);
            if (face.Orientation() == TopAbs_REVERSED) std::swap(b, c);
            for (int index : {a, b, c}) {
                result->triangles.push_back(point(triangulation->Node(index).Transformed(location.Transformation())));
                gp_Dir normal = triangulation->Normal(index);
                if (face.Orientation() == TopAbs_REVERSED) normal.Reverse();
                normal.Transform(location.Transformation());
                result->triangle_normals.push_back({normal.X(), normal.Y(), normal.Z()});
            }
        }
    }
    TopTools_IndexedMapOfShape vertices;
    TopExp::MapShapes(result->shape, TopAbs_VERTEX, vertices);
    for (int i = 1; i <= vertices.Extent(); ++i)
        result->vertices.push_back(point(BRep_Tool::Pnt(TopoDS::Vertex(vertices(i)))));

    TopTools_IndexedMapOfShape edges;
    TopExp::MapShapes(result->shape, TopAbs_EDGE, edges);
    for (int i = 1; i <= edges.Extent(); ++i) {
        BRepAdaptor_Curve curve(TopoDS::Edge(edges(i)));
        GCPnts_QuasiUniformDeflection samples(curve, 0.001);
        if (!samples.IsDone() || samples.NbPoints() < 2)
            throw std::runtime_error("OCCT edge discretization failed");
        ArcPoint previous = point(samples.Value(1));
        for (int sample = 2; sample <= samples.NbPoints(); ++sample) {
            ArcPoint current = point(samples.Value(sample));
            result->edge_lines.push_back(previous);
            result->edge_lines.push_back(current);
            previous = current;
        }
    }
    if (result->triangles.empty()) throw std::runtime_error("Empty tessellation");
    if (result->edge_lines.empty()) throw std::runtime_error("Empty edge discretization");
    return result.release();
}

// Every throwing operation is contained here. Null indicates an error readable on this thread.
template <typename F> static ArcShape* guarded(F create) noexcept {
    last_error[0] = '\0';
    try { return create(); }
    catch (const Standard_Failure& e) { error(e.GetMessageString()); }
    catch (const std::exception& e) { error(e.what()); }
    catch (...) { error("Unknown C++ exception"); }
    return nullptr;
}

template <typename F> static ArcLineSet* guarded_lines(F create) noexcept {
    last_error[0] = '\0';
    try { return create(); }
    catch (const Standard_Failure& e) { error(e.GetMessageString()); }
    catch (const std::exception& e) { error(e.what()); }
    catch (...) { error("Unknown C++ exception"); }
    return nullptr;
}

extern "C" {
const char* arc_occt_version() noexcept { return OCC_VERSION_COMPLETE; }
const char* arc_last_error() noexcept { return last_error; }

ArcShape* arc_make_box(double side) noexcept {
    return guarded([&]() {
        if (!std::isfinite(side) || side < 1e-6 || side > 1e6)
            throw std::invalid_argument("Box side must be finite and within 1e-6..1e6 meters");
        return finish(BRepPrimAPI_MakeBox(gp_Pnt(-side / 2, -side / 2, 0), side, side, side).Shape());
    });
}

ArcShape* arc_make_nurbs_patch() noexcept {
    return guarded([]() {
        // A genuinely rational biquadratic surface (non-unit center weight).
        TColgp_Array2OfPnt poles(1, 3, 1, 3);
        TColStd_Array2OfReal weights(1, 3, 1, 3);
        for (int u = 1; u <= 3; ++u) for (int v = 1; v <= 3; ++v) {
            const bool center = u == 2 && v == 2;
            poles.SetValue(u, v, gp_Pnt((u - 2) * 0.25, (v - 2) * 0.25, center ? 0.4 : 0.0));
            weights.SetValue(u, v, center ? 2.0 : 1.0);
        }
        TColStd_Array1OfReal knots(1, 2); knots(1) = 0.0; knots(2) = 1.0;
        TColStd_Array1OfInteger multiplicities(1, 2); multiplicities(1) = 3; multiplicities(2) = 3;
        Handle(Geom_BSplineSurface) surface = new Geom_BSplineSurface(
            poles, weights, knots, knots, multiplicities, multiplicities, 2, 2);
        if (!surface->IsURational() && !surface->IsVRational()) throw std::runtime_error("Expected rational NURBS");
        return finish(BRepBuilderAPI_MakeFace(surface, 1e-7).Face());
    });
}

ArcLineSet* arc_visible_edge_lines(
    const ArcShape* shape,
    double eye_x, double eye_y, double eye_z,
    double target_x, double target_y, double target_z,
    double up_x, double up_y, double up_z,
    bool perspective) noexcept {
    return guarded_lines([&]() {
        if (!shape) throw std::invalid_argument("Shape is null");
        const gp_Pnt eye(eye_x, eye_y, eye_z);
        const gp_Pnt target(target_x, target_y, target_z);
        const gp_Vec forward(eye, target);
        const gp_Vec up(up_x, up_y, up_z);
        if (forward.SquareMagnitude() < 1e-18 || up.SquareMagnitude() < 1e-18)
            throw std::invalid_argument("Invalid camera vectors");
        const gp_Vec right = forward.Crossed(up);
        if (right.SquareMagnitude() < 1e-18)
            throw std::invalid_argument("Camera up is parallel to view direction");

        // HLR's Ax2 Z direction points from the projection plane toward the
        // observer, opposite to the camera's eye-to-target direction.
        const gp_Ax2 view(target, gp_Dir(-forward), gp_Dir(right));
        const double focus = eye.Distance(target);
        const HLRAlgo_Projector projector = perspective
            ? HLRAlgo_Projector(view, focus)
            : HLRAlgo_Projector(view);

        Handle(HLRBRep_PolyAlgo) algorithm = new HLRBRep_PolyAlgo();
        algorithm->Load(shape->shape);
        algorithm->Projector(projector);
        algorithm->Update();

        auto result = std::make_unique<ArcLineSet>();
        algorithm->InitHide();
        while (algorithm->MoreHide()) {
            TopoDS_Shape source;
            Standard_Boolean regular1 = false;
            Standard_Boolean regularN = false;
            Standard_Boolean outline = false;
            Standard_Boolean internal = false;
            HLRAlgo_EdgeStatus status;
            const auto& segment = algorithm->Hide(
                status, source, regular1, regularN, outline, internal);
            // Match OCCT's visible sharp/outline extraction filter. Internal
            // triangulation and smooth/sewn edges are not geometric outlines.
            if (!internal && (!regular1 || outline)) {
                HLRAlgo_EdgeIterator intervals;
                for (intervals.InitVisible(status); intervals.MoreVisible(); intervals.NextVisible()) {
                    Standard_Real start = 0.0;
                    Standard_Real end = 0.0;
                    Standard_ShortReal start_tolerance = 0.0f;
                    Standard_ShortReal end_tolerance = 0.0f;
                    intervals.Visible(start, start_tolerance, end, end_tolerance);
                    const gp_XYZ delta = segment.Pnt2 - segment.Pnt1;
                    result->points.push_back(point(gp_Pnt(segment.Pnt1 + start * delta)));
                    result->points.push_back(point(gp_Pnt(segment.Pnt1 + end * delta)));
                }
            }
            algorithm->NextHide();
        }
        if (result->points.empty())
            throw std::runtime_error("OCCT hidden-line removal produced no visible edges");
        return result.release();
    });
}

void arc_shape_free(ArcShape* shape) noexcept { delete shape; }
void arc_line_set_free(ArcLineSet* lines) noexcept { delete lines; }
std::size_t arc_line_set_point_count(const ArcLineSet* lines) noexcept {
    return lines ? lines->points.size() : 0;
}
const ArcPoint* arc_line_set_points(const ArcLineSet* lines) noexcept {
    return lines ? lines->points.data() : nullptr;
}
std::size_t arc_triangle_point_count(const ArcShape* shape) noexcept { return shape->triangles.size(); }
const ArcPoint* arc_triangle_points(const ArcShape* shape) noexcept { return shape->triangles.data(); }
std::size_t arc_triangle_normal_count(const ArcShape* shape) noexcept { return shape->triangle_normals.size(); }
const ArcPoint* arc_triangle_normals(const ArcShape* shape) noexcept { return shape->triangle_normals.data(); }
std::size_t arc_edge_line_point_count(const ArcShape* shape) noexcept { return shape->edge_lines.size(); }
const ArcPoint* arc_edge_line_points(const ArcShape* shape) noexcept { return shape->edge_lines.data(); }
std::size_t arc_vertex_count(const ArcShape* shape) noexcept { return shape->vertices.size(); }
const ArcPoint* arc_vertices(const ArcShape* shape) noexcept { return shape->vertices.data(); }
double arc_volume(const ArcShape* shape) noexcept {
    try { GProp_GProps props; BRepGProp::VolumeProperties(shape->shape, props); return props.Mass(); }
    catch (const Standard_Failure& e) { error(e.GetMessageString()); }
    catch (...) { error("Volume calculation failed"); }
    return NAN;
}
}
