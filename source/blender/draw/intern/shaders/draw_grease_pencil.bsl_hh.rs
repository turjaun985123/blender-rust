//! Rust conversion of the upstream draw shader module `source/blender/draw/intern/shaders/draw_grease_pencil.bsl.hh`.
//!
//! The shader program itself is carried verbatim (comments removed) in
//! [`SHADER_SOURCE`], exactly as a host program would embed it for the GPU
//! backend compiler. Around it this module records, as typed host-side data,
//! everything the surrounding engine needs to wire the shader up: its include
//! dependencies, declared types and functions, resource bindings with their
//! slot expressions and access modes, preprocessor/constant definitions and
//! its entry points per stage. No GPU call is made here; a backend consumes
//! [`descriptor`] plus [`SHADER_SOURCE`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_grease_pencil.bsl.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 817;
/// Conversion status of this file.
pub const STATUS: &str = "written";
/// Short module name derived from the original file name.
pub const MODULE_NAME: &str = "draw_grease_pencil";
/// Human-readable summary of the stages this module provides.
pub const STAGES: &str = "library module: no entry point, included by other shaders";

/// Files the shader includes, in source order.
pub const INCLUDES: &[&str] = &[
    "draw_shader_shared.hh",
    "gpencil_shader_shared.hh",
    "gpu_shader_math_constants.bsl.hh",
    "gpu_shader_math_matrix_transform.bsl.hh",
    "gpu_shader_math_vector.bsl.hh",
    "gpu_shader_math_vector_safe.bsl.hh",
    "gpu_shader_utildefines.bsl.hh",
];
/// Types (structs/classes/enums) declared by the shader.
pub const STRUCTS: &[&str] = &[
    "GreasePencil",
];
/// Functions declared or defined by the shader, in first-appearance order.
pub const FUNCTIONS: &[&str] = &[
    "decode",
    "stroke_point_data",
    "stroke_point_uv",
    "stroke_point_fill_color",
    "process_vertex",
    "stroke_segment_mask",
    "ray_plane_intersection",
    "stroke_hardess_mask",
    "stroke_mask",
    "ndc_and_radius_to_screen_space",
    "screen_space_to_ndc",
    "screen_space_to_radius",
    "decode_aspect",
    "decode_uvrot",
    "decode_hardness",
    "decode_miter_limit",
    "project_to_screenspace",
    "stroke_thickness_modulate",
    "stroke_point_id",
    "is_stroke_vertex",
    "discard_ndc",
    "dot_segment",
    "get_rotation",
];
/// Preprocessor and constant definitions as `(name, value-expression)` pairs.
pub const DEFINITIONS: &[(&str, &str)] = &[
    ("point_id", "stroke_point_id(vertex_id)"),
    ("point_id", "stroke_point_id(vert_id)"),
];
/// Enumerator names declared by the shader, if any.
pub const ENUMERATORS: &[&str] = &[];

/// How a shader resource is bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Uniform,
    Storage,
    Sampler,
    PushConstant,
    CompilationConstant,
    SpecializationConstant,
}

/// One resource binding declared in the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub kind: BindingKind,
    /// Slot expression as written in the source (a number or a named slot).
    pub slot: &'static str,
    /// Access qualifier (`read`, `write`, `read_write`) or empty.
    pub access: &'static str,
    /// Declared member name the binding applies to, if identifiable.
    pub member: &'static str,
}

/// Every resource binding declared in the shader, in source order.
pub const BINDINGS: &[Binding] = &[
    Binding { kind: BindingKind::Sampler, slot: "0", access: "", member: "gp_pos_tx" },
    Binding { kind: BindingKind::Sampler, slot: "1", access: "", member: "gp_col_tx" },
];

/// Shader stage of an entry point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Vertex,
    Fragment,
    Compute,
}

/// One entry point of the shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryPoint {
    pub stage: Stage,
    pub name: &'static str,
    /// `local_size` expression for compute entries, empty otherwise.
    pub local_size: &'static str,
}

/// Every entry point declared in the shader (empty for library modules).
pub const ENTRY_POINTS: &[EntryPoint] = &[];

/// The shader source, comments removed, ready for a backend compiler.
pub const SHADER_SOURCE: &str = r##"
#pragma once

#include "draw_shader_shared.hh"
#include "gpencil_shader_shared.hh"
#include "gpu_shader_math_constants.bsl.hh"
#include "gpu_shader_math_matrix_transform.bsl.hh"
#include "gpu_shader_math_vector.bsl.hh"
#include "gpu_shader_math_vector_safe.bsl.hh"
#include "gpu_shader_utildefines.bsl.hh"

namespace draw {

static constexpr float MITER_LIMIT_TYPE_BEVEL = -1.0f;
static constexpr float MITER_LIMIT_TYPE_ROUND = -2.0f;

struct GreasePencil {
 private:
  [[sampler(0)]] samplerBuffer gp_pos_tx;
  [[sampler(1)]] samplerBuffer gp_col_tx;

 public:
  struct PointData {
    bool cyclical;
    int mat, stroke_id, point_id, packed_data;

    static PointData decode(int4 ma)
    {
      return {
          
          .cyclical = ma.z < 0,
          .mat = ma.x,
          .stroke_id = ma.y,
          
          .point_id = abs(ma.z),
          
          .packed_data = ma.w,
      };
    }
  };

  
  PointData stroke_point_data(int vertex_id) const
  {
    const int point_id = stroke_point_id(vertex_id);
    return PointData::decode(floatBitsToInt(texelFetch(gp_pos_tx, point_id * 3 + 1)));
  }

  
  float4 stroke_point_uv(int vertex_id) const
  {
    const int point_id = stroke_point_id(vertex_id);
    return texelFetch(gp_pos_tx, point_id * 3 + 2);
  }

  
  float4 stroke_point_fill_color(int vertex_id) const
  {
    const int point_id = stroke_point_id(vertex_id);
    return texelFetch(gp_col_tx, point_id * 2 + 1);
  }

  
  float4 process_vertex(int vert_id,
                        ObjectMatrices object,
                        ObjectInfos info,
                        ViewMatrices view,
                        float4 viewport_res,
                        
                        float3 &out_P,
                        
                        float3 &out_N,
                        
                        float4 &out_color,
                        
                        float &out_strength,
                        
                        float2 &out_uv,
                        
                        float2 &out_sspos_0,
                        float4 &out_sspos_1,
                        float4 &out_sspos_2,
                        float2 &out_sspos_3,
                        
                        float3 &out_point_length,
                        
                        float4 &out_aspect,
                        
                        float4 &out_thickness,
                        
                        float &out_hardness,
                        gpMaterialFlag material_flags = gpMaterialFlag(0u),
                        float2 alignment_rot = float2(1.0f, 0.0f)) const
  {
    const int point_id = stroke_point_id(vert_id);

    
    float4 pos = texelFetch(gp_pos_tx, (point_id - 1) * 3 + 0);
    const float4 pos1 = texelFetch(gp_pos_tx, (point_id + 0) * 3 + 0);
    const float4 pos2 = texelFetch(gp_pos_tx, (point_id + 1) * 3 + 0);
    float4 pos3 = texelFetch(gp_pos_tx, (point_id + 2) * 3 + 0);
    int4 ma = floatBitsToInt(texelFetch(gp_pos_tx, (point_id - 1) * 3 + 1));
    const int4 ma1 = floatBitsToInt(texelFetch(gp_pos_tx, (point_id + 0) * 3 + 1));
    const int4 ma2 = floatBitsToInt(texelFetch(gp_pos_tx, (point_id + 1) * 3 + 1));
    int4 ma3 = floatBitsToInt(texelFetch(gp_pos_tx, (point_id + 2) * 3 + 1));
    const float4 uv1 = texelFetch(gp_pos_tx, (point_id + 0) * 3 + 2);
    const float4 uv2 = texelFetch(gp_pos_tx, (point_id + 1) * 3 + 2);

    const float4 col1 = texelFetch(gp_col_tx, (point_id + 0) * 2 + 0);
    const float4 col2 = texelFetch(gp_col_tx, (point_id + 1) * 2 + 0);
    const float4 fcol1 = texelFetch(gp_col_tx, (point_id + 0) * 2 + 1);

    
    const float &thickness1 = pos1.w;
    const float &thickness2 = pos2.w;
    const float &strength1 = uv1.w;
    const float &strength2 = uv2.w;

    float4 out_ndc;

    if (is_stroke_vertex(vert_id)) {
      uint placement_mode = material_flags & GP_DOTS_PLACEMENT_MODE;
      bool is_single_dot = placement_mode == GP_DOTS_PLACEMENT_MODE_COUNT &&
                           out_point_length.z == 1.0f;
      bool is_dot = flag_test(material_flags, GP_STROKE_ALIGNMENT);
      bool is_squares = !flag_test(material_flags, GP_STROKE_DOTS);

      bool is_first = (ma.x == -1);
      bool is_last = (ma3.x == -1);
      bool is_single = is_first && (ma2.x == -1);

      PointData point_data1 = PointData::decode(ma1);
      PointData point_data2 = PointData::decode(ma2);

      
      if (point_data1.cyclical && !is_single) {
        if (is_first) {
          
          PointData point_data = PointData::decode(ma);
          int last_stroke_id = point_data.stroke_id;
          ma = floatBitsToInt(texelFetch(gp_pos_tx, (last_stroke_id - 2) * 3 + 1));
          pos = texelFetch(gp_pos_tx, (last_stroke_id - 2) * 3 + 0);
        }

        if (is_last) {
          PointData point_data3 = PointData::decode(ma3);
          int first_stroke_id = point_data3.stroke_id;
          ma3 = floatBitsToInt(texelFetch(gp_pos_tx, (first_stroke_id + 2) * 3 + 1));
          pos3 = texelFetch(gp_pos_tx, (first_stroke_id + 2) * 3 + 0);
        }
      }

      
      if (!is_dot && is_single) {
        is_dot = true;
        is_squares = false;
        is_single_dot = true;
      }

      
      if (!(is_dot && is_single_dot) && ma2.x == -1) {
        return discard_ndc();
      }

      
      float x = float(vert_id & 1) * 2.0f - 1.0f; 
      float y = float(vert_id & 2) - 1.0f;        

      bool use_curr = (is_dot && is_single_dot) || (x == -1.0f);

      float3 wpos0 = transform_point(object.model, pos.xyz);
      float3 wpos1 = transform_point(object.model, pos1.xyz);
      float3 wpos2 = transform_point(object.model, pos2.xyz);
      float3 wpos3 = transform_point(object.model, pos3.xyz);
      float3 wpos_adj = (use_curr) ? wpos0 : wpos3;

      float3 T;
      if (is_dot && is_single_dot) {
        
        T = view.right();
      }
      else if (use_curr && ma.x != -1) {
        T = wpos1 - wpos_adj;
      }
      else {
        T = wpos2 - wpos1;
      }
      T = safe_normalize(T);

      float3 B = cross(T, view.forward());
      out_N = normalize(cross(B, T));

      float4 ndc0 = view.point_world_to_homogenous(wpos0);
      float4 ndc1 = view.point_world_to_homogenous(wpos1);
      float4 ndc2 = view.point_world_to_homogenous(wpos2);
      float4 ndc3 = view.point_world_to_homogenous(wpos3);

      out_ndc = (use_curr) ? ndc1 : ndc2;
      out_P = (use_curr) ? wpos1 : wpos2;
      out_strength = abs((use_curr) ? strength1 : strength2);

      float radius1 = stroke_thickness_modulate(object, view, thickness1, viewport_res) / 2.0f;
      float radius2 = stroke_thickness_modulate(object, view, thickness2, viewport_res) / 2.0f;

      float2 ss0 = project_to_screenspace(ndc0, viewport_res);
      float4 ss1 = ndc_and_radius_to_screen_space(ndc1, radius1, viewport_res.xy);
      float4 ss2 = ndc_and_radius_to_screen_space(ndc2, radius2, viewport_res.xy);
      float2 ss3 = project_to_screenspace(ndc3, viewport_res);

      
      float2 line = safe_normalize(ss2.xy - ss1.xy);
      float2 line1 = safe_normalize(ss1.xy - ss0);
      float2 line2 = safe_normalize(ss3 - ss2.xy);
      float2 line_adj = (use_curr) ? line1 : line2;

      float thickness = abs((use_curr) ? thickness1 : thickness2);
      thickness = stroke_thickness_modulate(object, view, thickness, viewport_res);
      
      float clamped_thickness = max(0.0f, thickness);

      out_uv = float2(x, y) * 0.5f + 0.5f;
      out_hardness = decode_hardness(use_curr ? point_data1.packed_data : point_data2.packed_data);

      out_sspos_1 = ss1;
      if (ma2.x != -1) {
        out_sspos_2 = ss2;
      }
      else {
        out_sspos_2 = out_sspos_1;
      }
      if (ma.x != -1) {
        out_sspos_0 = ss0;
      }
      else {
        out_sspos_0 = out_sspos_1.xy;
      }
      if (ma3.x != -1) {
        out_sspos_3 = ss3;
      }
      else {
        out_sspos_3 = out_sspos_2.xy;
      }

      
      out_point_length.xy = float2(uv1.z, uv2.z);

      if (is_dot && !is_single_dot) {
        out_thickness.x = clamped_thickness / out_ndc.w;
        out_thickness.y = thickness / out_ndc.w;

        
        float uv_rot = decode_uvrot(point_data1.packed_data);
        float2 x_axis = get_rotation(object,
                                     view,
                                     viewport_res,
                                     material_flags,
                                     alignment_rot,
                                     ma,
                                     ma2,
                                     line,
                                     line_adj,
                                     wpos1,
                                     uv_rot,
                                     ss1.xy);
        out_aspect.xy = decode_aspect(point_data1.packed_data);
        
        out_aspect.xy = 1.0f / out_aspect.xy;
        out_aspect.zw = x_axis;

        out_ndc = dot_segment(float2(x, y), ss1, ss2, is_squares, viewport_res);

        out_ndc /= out_ndc.w;
        out_ndc.z = (use_curr) ? (ndc1.z / ndc1.w) : (ndc2.z / ndc2.w);

        out_uv.x = (use_curr) ? uv1.z : uv2.z;
      }
      else if (is_dot && is_single_dot) {
        
        float uv_rot = decode_uvrot(point_data1.packed_data);
        float2 x_axis = get_rotation(object,
                                     view,
                                     viewport_res,
                                     material_flags,
                                     alignment_rot,
                                     ma,
                                     ma2,
                                     line,
                                     line_adj,
                                     wpos1,
                                     uv_rot,
                                     ss1.xy);
        
        float2 y_axis = float2(-x_axis.y, x_axis.x);

        out_aspect.xy = decode_aspect(point_data1.packed_data);
        out_aspect.zw = x_axis;

        x *= out_aspect.x;
        y *= out_aspect.y;

        
        out_aspect.xy = float2(1.0f);

        out_ndc.xy += (x * x_axis + y * y_axis) * viewport_res.zw * clamped_thickness;
        out_sspos_0.xy = ss1.xy + x_axis * 0.5f;

        out_thickness.x = (is_squares) ? 1e18f : (clamped_thickness / out_ndc.w);
        out_thickness.y = (is_squares) ? 1e18f : (thickness / out_ndc.w);
        out_thickness.z = MITER_LIMIT_TYPE_ROUND;
        out_thickness.w = MITER_LIMIT_TYPE_ROUND;
      }
      else {
        bool is_stroke_start = (ma.x == -1 && x == -1.0f);
        bool is_stroke_end = (ma3.x == -1 && x == 1.0f);

        float miter_limit1 = decode_miter_limit(point_data1.packed_data);
        float miter_limit2 = decode_miter_limit(point_data2.packed_data);

        float cos_angle1 = -dot(line, line1);
        float cos_angle2 = -dot(line, line2);

        out_thickness.z = miter_limit1;
        out_thickness.w = miter_limit2;

        if (cos_angle1 > miter_limit1 && miter_limit1 != MITER_LIMIT_TYPE_ROUND) {
          out_thickness.z = MITER_LIMIT_TYPE_BEVEL;
        }
        if (cos_angle2 > miter_limit2 && miter_limit2 != MITER_LIMIT_TYPE_ROUND) {
          out_thickness.w = MITER_LIMIT_TYPE_BEVEL;
        }

        float miter_limit = use_curr ? miter_limit1 : miter_limit2;

        if (miter_limit == MITER_LIMIT_TYPE_BEVEL || miter_limit == MITER_LIMIT_TYPE_ROUND) {
          miter_limit = 0.5f; 
        }

        
        miter_limit = max(miter_limit, 0.5f);

        
        float2 miter_tan = safe_normalize(line_adj + line);
        float miter_dot = dot(miter_tan, line_adj);
        float cos_angle_adj = (use_curr) ? cos_angle1 : cos_angle2;
        
        bool miter_break = cos_angle_adj > miter_limit;
        miter_tan = (miter_break || is_stroke_start || is_stroke_end) ? line :
                                                                        (miter_tan / miter_dot);
        
        float2 miter = float2(-miter_tan.y, miter_tan.x);

        out_thickness.x = clamped_thickness / out_ndc.w;
        out_thickness.y = thickness / out_ndc.w;
        out_aspect = float4(1.0f, 1.0f, 1.0f, 0.0f);

        float2 screen_ofs = miter * y;

        
        if ((is_stroke_start && strength1 > 0.0f) || (is_stroke_end && thickness1 > 0.0f) ||
            (miter_break && !is_stroke_start && !is_stroke_end))
        {
          screen_ofs += line * x;
        }

        out_ndc.xy += screen_ofs * viewport_res.zw * clamped_thickness;

        out_uv.x = (use_curr) ? uv1.z : uv2.z;
      }

      out_color = (use_curr) ? col1 : col2;
    }
    else {
      out_P = transform_point(object.model, pos1.xyz);
      out_ndc = view.point_world_to_homogenous(out_P);
      out_uv = uv1.xy;
      out_thickness.x = 1e18f;
      out_thickness.y = 1e20f;
      out_thickness.z = MITER_LIMIT_TYPE_ROUND;
      out_thickness.w = MITER_LIMIT_TYPE_ROUND;
      out_hardness = 1.0f;
      out_aspect = float4(1.0f, 1.0f, 1.0f, 0.0f);
      out_sspos_0 = float2(0.0f);
      out_sspos_1 = float4(0.0f);
      out_sspos_2 = float4(0.0f);
      out_sspos_3 = float2(0.0f);
      out_point_length = float3(0.0f);

      
      float3 V = view.world_incident_vector(object.model[3].xyz);
      float3 N = object.normal_world_to_object(V);
      N *= info.orco_mul;
      N = object.normal_world_to_object(N);
      out_N = safe_normalize(N);

      
      out_color = float4(fcol1.rgb, floor(fcol1.a / 10.0f) / 10000.0f);

      
      out_ndc.z += 0.000002f;
    }

    return out_ndc;
  }

  
  static float stroke_segment_mask(float2 frag_co,
                                   float2 p1,
                                   float2 p2,
                                   float2 p0,
                                   float2 p3,
                                   float thickness,
                                   float hardfac,
                                   float2 miter_limit)
  {
    bool both_round = miter_limit.x == MITER_LIMIT_TYPE_ROUND &&
                      miter_limit.y == MITER_LIMIT_TYPE_ROUND;

    bool is_start = distance_squared(p0, p1) < 1e-6f;
    bool is_end = distance_squared(p2, p3) < 1e-6f;
    bool both_ends = is_start && is_end;

    float radius = thickness * 0.5f;
    float2 pos1 = frag_co.xy - p1;
    float2 line1 = p2 - p1;
    float2 tan1 = orthogonal(line1);
    float len_sq1 = length_squared(line1);

    
    float t1 = dot(pos1, line1) / len_sq1;

    
    float dist = length_squared(pos1 - saturate(t1) * line1);

    if (both_round || both_ends) {
      dist = sqrt(dist) / radius;
      return stroke_hardess_mask(dist, hardfac);
    }

    float2 line0 = p1 - p0;
    float2 tan0 = orthogonal(line0);
    float len_sq0 = length_squared(line0);

    float2 pos2 = frag_co.xy - p2;
    float2 line2 = p3 - p2;
    float2 tan2 = orthogonal(line2);
    float len_sq2 = length_squared(line2);

    
    float t0 = dot(pos1, line0);
    float t2 = dot(pos2, line2);

    
    float2 tan_norm0 = tan0 / sqrt(len_sq0);
    float2 tan_norm1 = tan1 / sqrt(len_sq1);
    float2 tan_norm2 = tan2 / sqrt(len_sq2);

    
    float dist_sq_1 = length_squared(pos1 - t1 * line1);

    
    if (t1 <= 0.0f && t0 >= 0.0f && !is_start && miter_limit.x != MITER_LIMIT_TYPE_ROUND) {
      if (miter_limit.x == MITER_LIMIT_TYPE_BEVEL) {
        
        float2 bevel_tan = orthogonal(tan_norm0 - tan_norm1);

        dist = dot(pos1, bevel_tan) / dot(tan_norm1, bevel_tan);
        dist *= dist;
      }
      else {
        
        dist = dist_sq_1;
      }
    }

    
    if (t1 >= 1.0f && t2 <= 0.0f && !is_end && miter_limit.y != MITER_LIMIT_TYPE_ROUND) {
      if (miter_limit.y == MITER_LIMIT_TYPE_BEVEL) {
        
        float2 bevel_tan = orthogonal(tan_norm2 - tan_norm1);

        dist = dot(pos2, bevel_tan) / dot(tan_norm1, bevel_tan);
        dist *= dist;
      }
      else {
        
        dist = dist_sq_1;
      }
    }

    dist = sqrt(dist) / radius;
    return stroke_hardess_mask(dist, hardfac);
  }

  static float3 ray_plane_intersection(float3 ray_ori, float3 ray_dir, float4 plane)
  {
    float d = dot(plane.xyz, ray_dir);
    float3 plane_co = plane.xyz * (-plane.w / dot(plane.xyz, plane.xyz));
    float3 h = ray_ori - plane_co;
    float lambda = -dot(plane.xyz, h) / ((abs(d) < 1e-8f) ? 1e-8f : d);
    return ray_ori + ray_dir * lambda;
  }

  static float stroke_hardess_mask(float dist, float hardfac)
  {
    dist = clamp(1.0f - dist, 0.0f, 1.0f);
    if (hardfac > 0.999f) {
      return step(1e-8f, dist);
    }
    
    float hardness = 1.0f - hardfac;
    dist = pow(dist, mix(0.0f, 10.0f, hardness));
    return smoothstep(0.0f, 1.0f, dist);
  }

  static float stroke_mask(float2 frag_co,
                           float2 p1,
                           float2 p2,
                           float2 p0,
                           float2 p3,
                           float2 uv,
                           uint mat_flag,
                           float thickness,
                           float hard_fac,
                           float2 miter_limit)
  {
    if (flag_test(mat_flag, GP_STROKE_ALIGNMENT)) {
      
      uv = uv * 2.0f - 1.0f;
      if (flag_test(mat_flag, GP_STROKE_DOTS)) {
        return stroke_hardess_mask(length(uv), hard_fac);
      }
      uv = abs(uv);
      return stroke_hardess_mask(max(uv.x, uv.y), hard_fac);
    }
    
    return stroke_segment_mask(frag_co, p1, p2, p0, p3, thickness, hard_fac, miter_limit);
  }

  static float4 ndc_and_radius_to_screen_space(float4 ndc, float radius, float2 viewport_res)
  {
    return float4(((ndc.xy / ndc.w) * 0.5f + 0.5f) * viewport_res, ndc.w, radius / ndc.w);
  }

  static float4 screen_space_to_ndc(float4 ss, float2 viewport_res)
  {
    return float4((ss.xy / viewport_res - 0.5f) * 2.0f * ss.z, 0.0f, ss.z);
  }

  static float screen_space_to_radius(float4 ss)
  {
    return ss.w * ss.z;
  }

 private:
  static float2 decode_aspect(int packed_data)
  {
    float asp = float(uint(packed_data) & 0x1FFu) * (1.0f / 255.0f);
    return (asp > 1.0f) ? float2(1.0f, (asp - 1.0f)) : float2(asp, 1.0f);
  }

  static float decode_uvrot(int packed_data)
  {
    uint udata = uint(packed_data);
    float uvrot = 1e-8f + float((udata & 0x1FE00u) >> 9u) * (1.0f / 255.0f);
    return ((udata & 0x20000u) != 0u) ? -uvrot : uvrot;
  }

  static float decode_hardness(int packed_data)
  {
    return float((uint(packed_data) & 0x3FC0000u) >> 18u) * (1.0f / 255.0f);
  }

  static float decode_miter_limit(int packed_data)
  {
    uint miter_data = (uint(packed_data) & 0xFC000000u) >> 26u;
    if (miter_data == GP_CORNER_TYPE_ROUND_BITS) {
      return MITER_LIMIT_TYPE_ROUND;
    }
    if (miter_data == GP_CORNER_TYPE_BEVEL_BITS) {
      return MITER_LIMIT_TYPE_BEVEL;
    }
    float miter_angle = float(miter_data) * (M_PI / GP_CORNER_TYPE_MITER_NUMBER);
    return cos(miter_angle);
  }

  static float2 project_to_screenspace(float4 v, float4 viewport_res)
  {
    return ((v.xy / v.w) * 0.5f + 0.5f) * viewport_res.xy;
  }

  static float stroke_thickness_modulate(ObjectMatrices object,
                                         ViewMatrices view,
                                         float thickness,
                                         float4 viewport_res)
  {
    
    thickness = length(to_float3x3(object.model) * float3(thickness * M_SQRT1_3));

    
    thickness *= view.winmat[1][1] * viewport_res.y;

    return thickness;
  }

  static int stroke_point_id(int vertex_id)
  {
    return (vertex_id & ~GP_IS_STROKE_VERTEX_BIT) >> GP_VERTEX_ID_SHIFT;
  }

  static bool is_stroke_vertex(int vertex_id)
  {
    return flag_test(vertex_id, GP_IS_STROKE_VERTEX_BIT);
  }

  static float4 discard_ndc()
  {
    
    return float4(0.0f, 0.0f, -3e36f, 0.0f);
  }

  
  static float4 dot_segment(
      float2 xy, float4 ss1, float4 ss2, bool is_squares, float4 viewport_res)
  {
    float l = 0.0f;
    float2 local_x = safe_normalize_and_get_length(ss2.xy - ss1.xy, l);
    float2 local_y = orthogonal(local_x);

    float r1 = ss1.w;
    float r2 = ss2.w;

    
    if (is_squares) {
      r1 *= M_SQRT2;
      r2 *= M_SQRT2;
    }

    float x = xy.x;
    float y = xy.y;

    float max_r = max(r1, r2);
    float a = r2 - r1;
    float cos_theta = -a / l;
    float sin_theta = sqrt(1.0f - cos_theta * cos_theta);
    float tan_half_theta = (1.0f - cos_theta) / sin_theta;

    
    if (ss1.z < 0.0f || ss2.z < 0.0f) {
      return discard_ndc();
    }

    float2 local = float2(0.0f, 0.0f);

    
    if (abs(cos_theta) > 1.0f) {
      if (r1 > r2) {
        local = xy * r1;
      }
      else {
        local = xy * r2 + float2(l, 0.0f);
      }
    }
    else {
      
      float area_trapezoid = 0.5f * (r1 / tan_half_theta + r2 * tan_half_theta);
      float area_rectangle = max_r;

      
      if (area_trapezoid < area_rectangle) {
        if (x == -1.0f) {
          local.x += -r1;
          local.y += y * r1 / tan_half_theta;
        }
        else {
          local.x += l + r2;
          local.y += y * r2 * tan_half_theta;
        }
      }
      else {
        if (x == -1.0f) {
          local.x -= r1;
          local.y += y * max_r;
        }
        else {
          local.x += l + r2;
          local.y += y * max_r;
        }
      }
    }

    float2 ssp = ss1.xy + local.x * local_x + local.y * local_y;

    float z_depth = mix(ss1.z, ss2.z, 0.5f);
    return screen_space_to_ndc(float4(ssp, z_depth, 0.0f), viewport_res.xy);
  }

  static float2 get_rotation(ObjectMatrices object,
                             ViewMatrices view,
                             float4 viewport_res,
                             gpMaterialFlag material_flags,
                             float2 alignment_rot,
                             int4 ma,
                             int4 ma2,
                             float2 line,
                             float2 line_adj,
                             float3 wpos1,
                             float uv_rot,
                             float2 ss1)
  {
    uint alignment_mode = material_flags & GP_STROKE_ALIGNMENT;

    
    if (alignment_mode == GP_STROKE_ALIGNMENT_STROKE && ma.x == -1 && ma2.x == -1) {
      alignment_mode = GP_STROKE_ALIGNMENT_OBJECT;
    }

    float2 x_axis;
    if (alignment_mode == GP_STROKE_ALIGNMENT_STROKE) {
      x_axis = (ma2.x == -1) ? line_adj : line;
    }
    else if (alignment_mode == GP_STROKE_ALIGNMENT_FIXED) {
      
      x_axis = float2(1.0f, 0.0f);
    }
    else { 
      float4 ndc_x = view.point_world_to_homogenous(wpos1 + object.model[0].xyz);
      float2 ss_x = project_to_screenspace(ndc_x, viewport_res);
      x_axis = safe_normalize(ss_x - ss1);
    }

    float rot_sin = sqrt(max(0.0f, 1.0f - uv_rot * uv_rot)) * sign(uv_rot);
    float rot_cos = abs(uv_rot);
    
    x_axis = float2x2(rot_cos, -rot_sin, rot_sin, rot_cos) * x_axis;
    x_axis = float2x2(alignment_rot.x, -alignment_rot.y, alignment_rot.y, alignment_rot.x) *
             x_axis;

    return x_axis;
  }
};

}
##";

/// Host-side descriptor bundling the module's wiring metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderDescriptor {
    pub name: &'static str,
    pub stages: &'static str,
    pub includes: &'static [&'static str],
    pub bindings: &'static [Binding],
    pub entry_points: &'static [EntryPoint],
    pub source: &'static str,
}

/// Descriptor for this shader module.
pub fn descriptor() -> ShaderDescriptor {
    ShaderDescriptor {
        name: MODULE_NAME,
        stages: STAGES,
        includes: INCLUDES,
        bindings: BINDINGS,
        entry_points: ENTRY_POINTS,
        source: SHADER_SOURCE,
    }
}

/// Bindings of one kind, in declaration order.
pub fn bindings_of_kind(kind: BindingKind) -> Vec<&'static Binding> {
    BINDINGS.iter().filter(|b| b.kind == kind).collect()
}

/// Entry point with the given name, if this module declares it.
pub fn entry_point(name: &str) -> Option<&'static EntryPoint> {
    ENTRY_POINTS.iter().find(|e| e.name == name)
}

/// Value expression of a definition by name, if present.
pub fn definition(name: &str) -> Option<&'static str> {
    DEFINITIONS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Number of work-groups needed to cover `items` with groups of `group_size`.
/// Returns 0 for an empty range; a zero group size is treated as 1 so the
/// caller never divides by zero on a malformed dispatch.
pub fn work_groups(items: u32, group_size: u32) -> u32 {
    let group = group_size.max(1);
    items.div_ceil(group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_descriptor_agree() {
        let d = descriptor();
        assert_eq!(d.name, MODULE_NAME);
        assert!(!d.source.is_empty());
        assert_eq!(d.bindings.len(), BINDINGS.len());
        assert_eq!(d.entry_points.len(), ENTRY_POINTS.len());
    }

    #[test]
    fn declared_names_appear_in_source() {
        for name in STRUCTS {
            assert!(SHADER_SOURCE.contains(name), "type {name} missing");
        }
        for entry in ENTRY_POINTS {
            assert!(SHADER_SOURCE.contains(entry.name));
            assert_eq!(entry_point(entry.name), Some(entry));
        }
    }

    #[test]
    fn binding_kinds_partition_all_bindings() {
        let total: usize = [
            BindingKind::Uniform,
            BindingKind::Storage,
            BindingKind::Sampler,
            BindingKind::PushConstant,
            BindingKind::CompilationConstant,
            BindingKind::SpecializationConstant,
        ]
        .iter()
        .map(|k| bindings_of_kind(*k).len())
        .sum();
        assert_eq!(total, BINDINGS.len());
    }

    #[test]
    fn work_group_math() {
        assert_eq!(work_groups(0, 64), 0);
        assert_eq!(work_groups(64, 64), 1);
        assert_eq!(work_groups(65, 64), 2);
        assert_eq!(work_groups(10, 0), 10);
    }
}
